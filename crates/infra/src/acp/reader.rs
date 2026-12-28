use std::collections::{HashMap, HashSet};

use about_core::agent::{Ask, Event, Start};
use serde_json::{Value, json};

use super::tool::Tool;
use super::{Opening, wire};
use crate::pipe::Script;
use crate::tools;

const TRIES: usize = 3;
const MUTE: &str = "o agente terminou sem responder";
const REFUSED: &str = "o agente recusou o pedido";
const FULL: &str = "a resposta passou do limite do modelo";

#[derive(Default, PartialEq)]
enum Stage {
    #[default]
    Greeting,
    Opening,
    Tuning(HashSet<u64>),
    Ready,
}

struct Pending {
    id: Value,
    allow: Option<String>,
    deny: Option<String>,
}

pub struct Reader {
    opening: Opening,
    servers: Vec<Value>,
    stage: Stage,
    session: String,
    waiting: Option<String>,
    prompt: Option<u64>,
    last: u64,
    stopping: bool,
    busy: bool,
    spoke: bool,
    mute: bool,
    tools: HashMap<String, Tool>,
    asks: HashMap<String, Pending>,
    held: Vec<(String, String, Tool)>,
    faults: Vec<String>,
    outbox: Vec<Value>,
}

impl Script for Reader {
    fn read(&mut self, line: &str) -> Vec<Event> {
        let Ok(message) = serde_json::from_str::<Value>(line) else {
            return Vec::new();
        };
        match (message["method"].as_str(), &message["id"]) {
            (Some("session/update"), _) => self.update(&message["params"]["update"]),
            (Some("session/request_permission"), id) => self.asked(id, &message["params"]),
            (Some(_), Value::Null) => Vec::new(),
            (Some(_), id) => {
                self.outbox.push(wire::unknown(id));
                Vec::new()
            }
            (None, id) => match id.as_u64() {
                Some(id) => self.answered(id, &message),
                None => Vec::new(),
            },
        }
    }

    fn replies(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.outbox)
    }

    fn complain(&mut self, line: &str) -> Vec<Event> {
        let Some(fault) = (self.opening.complaint)(line) else {
            return Vec::new();
        };
        self.faults.push(fault.clone());
        if self.prompt.is_none() || self.stopping || self.faults.len() < TRIES {
            return Vec::new();
        }
        self.outbox.push(wire::cancel(&self.session));
        self.finish(Event::Failed(fault))
    }

    fn farewell(&mut self) -> Option<String> {
        self.faults.pop()
    }

    fn hesitates(&self) -> bool {
        self.mute || !self.held.is_empty()
    }

    fn settle(&mut self) -> Vec<Event> {
        if self.mute {
            let fault = self.faults.pop().unwrap_or_else(|| MUTE.to_owned());
            return self.finish(Event::Failed(fault));
        }
        let held = std::mem::take(&mut self.held);
        held.into_iter().map(|held| self.show(held)).collect()
    }
}

impl Reader {
    pub fn new(opening: Opening, servers: Vec<Value>) -> Self {
        let mut reader = Self {
            opening,
            servers,
            stage: Stage::default(),
            session: String::new(),
            waiting: None,
            prompt: None,
            last: 0,
            stopping: false,
            busy: false,
            spoke: false,
            mute: false,
            tools: HashMap::new(),
            asks: HashMap::new(),
            held: Vec::new(),
            faults: Vec::new(),
            outbox: Vec::new(),
        };
        reader.request("initialize", wire::initialize());
        reader
    }

    pub fn send(&mut self, text: &str) {
        self.waiting = Some(text.to_owned());
        self.flush();
    }

    pub fn stop(&mut self) -> Vec<Event> {
        if self.waiting.take().is_some() {
            return vec![Event::Stopped];
        }
        if self.prompt.is_some() && !self.stopping {
            self.stopping = true;
            self.outbox.push(wire::cancel(&self.session));
            self.hush();
        }
        Vec::new()
    }

    pub fn answer(&mut self, ask: &str, allow: bool) {
        if let Some(pending) = self.asks.remove(ask) {
            let option = if allow { pending.allow } else { pending.deny };
            self.outbox
                .push(wire::picked(&pending.id, option.as_deref()));
        }
    }

    fn request(&mut self, method: &str, params: Value) -> u64 {
        self.last += 1;
        self.outbox.push(wire::request(self.last, method, params));
        self.last
    }

    fn flush(&mut self) {
        if self.stage != Stage::Ready || self.prompt.is_some() {
            return;
        }
        let Some(text) = self.waiting.take() else {
            return;
        };
        let params = wire::prompt(&self.session, &text);
        self.prompt = Some(self.request("session/prompt", params));
        (self.busy, self.spoke, self.stopping) = (false, false, false);
        self.faults.clear();
        self.tools.clear();
    }

    fn answered(&mut self, id: u64, message: &Value) -> Vec<Event> {
        let error = Some(&message["error"]).filter(|error| !error.is_null());
        let result = &message["result"];
        if self.prompt == Some(id) {
            return self.ended(result, error);
        }
        match &mut self.stage {
            Stage::Greeting => match error {
                Some(error) => return vec![Event::Failed(wire::fault(error))],
                None => return self.enter(&result["agentCapabilities"]),
            },
            Stage::Opening => return self.entered(result, error),
            Stage::Tuning(steps) => {
                if let Some(error) = error {
                    return vec![Event::Failed(wire::fault(error))];
                }
                steps.remove(&id);
                if steps.is_empty() {
                    self.stage = Stage::Ready;
                    self.flush();
                }
            }
            Stage::Ready => {}
        }
        Vec::new()
    }

    fn enter(&mut self, able: &Value) -> Vec<Event> {
        let has = |name: &str| able["sessionCapabilities"][name].is_object();
        let own = &self.opening.session;
        let load = able["loadSession"] == true;
        let (method, from) = match &self.opening.start {
            Start::New => ("session/new", None),
            Start::Resume if has("resume") => ("session/resume", Some(own)),
            Start::Resume if load => ("session/load", Some(own)),
            Start::Fork { from, mark: None } if has("fork") => ("session/fork", Some(from)),
            Start::Resume | Start::Fork { .. } => return vec![Event::Lost],
        };
        let from = from.map(String::as_str);
        let params = wire::opening(from, &self.opening.folder, &self.servers);
        self.stage = Stage::Opening;
        self.request(method, params);
        Vec::new()
    }

    fn entered(&mut self, result: &Value, error: Option<&Value>) -> Vec<Event> {
        let start = self.opening.start.clone();
        if let Some(error) = error {
            return vec![match start {
                Start::New => Event::Failed(wire::fault(error)),
                Start::Resume | Start::Fork { .. } => Event::Lost,
            }];
        }
        self.session = match (result["sessionId"].as_str(), start) {
            (Some(id), _) => id.to_owned(),
            (None, Start::Resume) => self.opening.session.clone(),
            (None, _) => return vec![Event::Failed(MUTE.to_owned())],
        };
        let mut steps = HashSet::new();
        match self.model(&result["models"]) {
            Err(why) => return vec![Event::Failed(why)],
            Ok(Some(model)) => {
                let params = json!({ "sessionId": self.session, "modelId": model });
                steps.insert(self.request("session/set_model", params));
            }
            Ok(None) => {}
        }
        let modes = &result["modes"];
        let mode = self.opening.mode;
        if modes["currentModeId"] != mode && offers(&modes["availableModes"], "id", mode) {
            let params = json!({ "sessionId": self.session, "modeId": mode });
            steps.insert(self.request("session/set_mode", params));
        }
        let ready = steps.is_empty();
        self.stage = match ready {
            true => Stage::Ready,
            false => Stage::Tuning(steps),
        };
        if self.opening.start == Start::New {
            self.introduce();
        }
        self.flush();
        vec![Event::Named(self.session.clone())]
    }

    fn model(&self, models: &Value) -> Result<Option<String>, String> {
        let current = models["currentModelId"].as_str();
        let has = |model: &str| offers(&models["availableModels"], "modelId", model);
        let wanted = self.opening.model.as_deref();
        if let Some(model) = wanted.filter(|model| !has(model)) {
            let name = self.opening.name;
            return Err(format!("{name} não tem o modelo {model} agora"));
        }
        let Some(model) = wanted.or(current) else {
            return Ok(None);
        };
        let varied = self.opening.variant.map(|level| format!("{model}/{level}"));
        let varied = varied.filter(|model| has(model));
        Ok(varied.or(wanted.map(str::to_owned)))
    }

    fn introduce(&mut self) {
        let Some(text) = &mut self.waiting else {
            return;
        };
        let manner = self.opening.manner.trim();
        let manner = match manner.is_empty() {
            true => String::new(),
            false => format!("[about] Como o usuário quer que você responda:\n{manner}\n\n"),
        };
        *text = format!("[about] {}\n\n{manner}{text}", tools::GUIDE);
    }

    fn update(&mut self, update: &Value) -> Vec<Event> {
        if update["sessionUpdate"] == "usage_update" {
            let used = update["used"].as_u64().map(Event::Used);
            let room = update["size"].as_u64().map(Event::Room);
            return used.into_iter().chain(room).collect();
        }
        if self.prompt.is_none() || self.stopping {
            return Vec::new();
        }
        match update["sessionUpdate"].as_str() {
            Some("agent_message_chunk") => self.speak(&update["content"]),
            Some("tool_call" | "tool_call_update") => self.work(update),
            _ => Vec::new(),
        }
    }

    fn speak(&mut self, content: &Value) -> Vec<Event> {
        let Some(text) = content["text"].as_str().filter(|text| !text.is_empty()) else {
            return Vec::new();
        };
        let apart = self.busy && !self.spoke;
        (self.busy, self.spoke) = (true, true);
        self.faults.clear();
        let gap = apart.then(|| Event::Text("\n\n".to_owned()));
        let text = Event::Text(text.to_owned());
        gap.into_iter().chain([text]).collect()
    }

    fn work(&mut self, update: &Value) -> Vec<Event> {
        let Some(id) = update["toolCallId"].as_str() else {
            return Vec::new();
        };
        self.faults.clear();
        (self.busy, self.spoke) = (true, false);
        let tool = self.tools.entry(id.to_owned()).or_default();
        tool.learn(update);
        let begun = update["status"]
            .as_str()
            .is_some_and(|now| now != "pending");
        let mut events = Vec::new();
        if (begun || tool.known()) && !tool.told {
            tool.told = true;
            events.push(Event::Step(tool.step()));
        }
        if tool.known() {
            let ready = |held: &mut (String, String, Tool)| held.1 == id;
            let ready = self.held.extract_if(.., ready).collect::<Vec<_>>();
            events.extend(ready.into_iter().map(|held| self.show(held)));
        }
        events
    }

    fn asked(&mut self, id: &Value, params: &Value) -> Vec<Event> {
        if self.prompt.is_none() || self.stopping {
            self.outbox.push(wire::picked(id, None));
            return Vec::new();
        }
        let call = &params["toolCall"];
        let option = |kinds: [&str; 2]| {
            let options = params["options"].as_array()?;
            let mut found = kinds.iter().filter_map(|kind| {
                let option = options.iter().find(|option| option["kind"] == *kind)?;
                Some(option["optionId"].as_str()?.to_owned())
            });
            found.next()
        };
        let pending = Pending {
            id: id.clone(),
            allow: option(["allow_once", "allow_always"]),
            deny: option(["reject_once", "reject_always"]),
        };
        let ask = id.to_string();
        self.asks.insert(ask.clone(), pending);
        let mut tool = Tool::default();
        tool.learn(call);
        let of = call["toolCallId"].as_str().unwrap_or_default().to_owned();
        let held = (ask, of, tool);
        if self.tools.get(&held.1).is_some_and(Tool::known) {
            return vec![self.show(held)];
        }
        self.held.push(held);
        Vec::new()
    }

    fn show(&self, (id, call, own): (String, String, Tool)) -> Event {
        let tool = self.tools.get(&call).filter(|tool| tool.known());
        let tool = tool.unwrap_or(&own);
        Event::Ask(Ask {
            id,
            step: tool.step(),
            detail: tool.detail(),
        })
    }

    fn ended(&mut self, result: &Value, error: Option<&Value>) -> Vec<Event> {
        if self.stopping {
            return self.finish(Event::Stopped);
        }
        if let Some(error) = error {
            let fault = self.faults.pop();
            return self.finish(Event::Failed(fault.unwrap_or_else(|| wire::fault(error))));
        }
        match result["stopReason"].as_str() {
            Some("cancelled") => self.finish(Event::Stopped),
            Some("refusal") => self.finish(Event::Failed(REFUSED.to_owned())),
            Some("max_tokens" | "max_turn_requests") => self.finish(Event::Failed(FULL.to_owned())),
            _ => match self.faults.pop() {
                Some(fault) => self.finish(Event::Failed(fault)),
                None if self.busy => self.finish(Event::Done),
                None => {
                    self.mute = true;
                    Vec::new()
                }
            },
        }
    }

    fn finish(&mut self, event: Event) -> Vec<Event> {
        self.prompt = None;
        (self.stopping, self.mute) = (false, false);
        self.hush();
        vec![event]
    }

    fn hush(&mut self) {
        self.held.clear();
        let asks = std::mem::take(&mut self.asks);
        let replies = asks.values().map(|ask| wire::picked(&ask.id, None));
        self.outbox.extend(replies);
    }
}

fn offers(list: &Value, key: &str, wanted: &str) -> bool {
    let list = list.as_array().into_iter().flatten();
    list.into_iter().any(|item| item[key] == wanted)
}
