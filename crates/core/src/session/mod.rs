mod errand;
mod head;
mod origin;
mod recall;
mod topic;
mod turn;

use std::collections::VecDeque;

use uuid::Uuid;

use crate::agent::{Ask, End, Event, News, Step};

pub use errand::Errand;
pub use head::Head;
pub use origin::Origin;
pub use recall::recall;
pub use topic::{Topic, topics};
pub use turn::{Turn, Voice};

const NAME: usize = 80;
const PROCEED: &str = "Continue de onde parou.";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Idle,
    Working(Option<Step>),
    Waiting(Ask),
    Paused,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Queued {
    pub text: String,
    pub topic: Option<Uuid>,
}

#[derive(Debug, Default)]
pub struct Session {
    turns: Vec<Turn>,
    state: State,
    queue: VecDeque<Queued>,
    fault: Option<String>,
    pausing: bool,
    asks: VecDeque<Ask>,
    errands: Vec<Errand>,
    ended: Option<Uuid>,
    waking: Option<Uuid>,
    tools: Vec<Step>,
}

impl Session {
    pub fn restore(turns: Vec<Turn>) -> Self {
        Self {
            turns,
            ..Self::default()
        }
    }

    pub fn settled(&self) -> &[Turn] {
        match self.turns.split_last() {
            Some((last, rest)) if !self.idle() && last.voice == Voice::Agent => rest,
            _ => &self.turns,
        }
    }

    pub fn turns(&self) -> &[Turn] {
        &self.turns
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub fn asks(&self) -> Vec<&Ask> {
        let front = match &self.state {
            State::Waiting(ask) => Some(ask),
            _ => None,
        };
        front.into_iter().chain(&self.asks).collect()
    }

    pub fn queue(&self) -> &VecDeque<Queued> {
        &self.queue
    }

    pub fn errands(&self) -> &[Errand] {
        &self.errands
    }

    pub fn fault(&self) -> Option<&str> {
        self.fault.as_deref()
    }

    pub fn idle(&self) -> bool {
        self.state == State::Idle
    }

    pub fn write(&mut self, text: &str, topic: Option<Uuid>) -> Option<String> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        let queued = Queued {
            text: text.to_owned(),
            topic,
        };
        if self.idle() || self.state == State::Paused {
            return Some(self.begin(queued));
        }
        self.queue.push_back(queued);
        None
    }

    pub fn apply(&mut self, event: Event) -> Option<String> {
        let event = match event {
            Event::Errand(id, news) => {
                self.errand(id, news);
                return None;
            }
            Event::Woke => {
                self.wake();
                return None;
            }
            event => event,
        };
        if matches!(event, Event::Closed | Event::Lost) {
            self.cut();
        }
        let ending = matches!(event, Event::Done | Event::Stopped | Event::Failed(_));
        if ending || matches!(event, Event::Closed | Event::Lost) {
            self.asks.clear();
        }
        if self.idle() || self.state == State::Paused {
            return None;
        }
        match event {
            Event::Text(text) => {
                self.reply().push_str(&text);
                self.advance(Step::Write);
            }
            Event::Step(step) => {
                self.equip(&step);
                self.advance(step);
            }
            Event::Ask(ask) if self.waiting() => self.asks.push_back(ask),
            Event::Ask(ask) => self.state = State::Waiting(ask),
            Event::Done => return self.next(),
            Event::Call(_) | Event::Errand(..) | Event::Woke => {}
            Event::Stopped if std::mem::take(&mut self.pausing) => self.state = State::Paused,
            Event::Stopped => self.state = State::Idle,
            Event::Lost => return self.again(),
            Event::Failed(why) => self.fail(why),
            Event::Closed => self.fail("o agente fechou a conversa".to_owned()),
        }
        None
    }

    pub fn answered(&mut self) {
        let State::Waiting(ask) = std::mem::take(&mut self.state) else {
            return;
        };
        self.state = match self.asks.pop_front() {
            Some(next) => State::Waiting(next),
            None => State::Working(None),
        };
        if ask.step == Step::Plan {
            let reply = self.reply();
            if !reply.is_empty() {
                reply.push_str("\n\n");
            }
            reply.push_str(&ask.detail);
            reply.push_str("\n\n");
        }
    }

    pub fn attended(&mut self, errand: &str, ask: &str) {
        let errand = self.errands.iter_mut().find(|item| item.id == errand);
        if let Some(errand) = errand {
            errand.asks.retain(|item| item.id != ask);
        }
    }

    pub fn cut(&mut self) {
        let running = self.errands.iter_mut().filter(|errand| errand.running());
        running.for_each(|errand| errand.finish(End::Stopped));
    }

    pub fn pause(&mut self) -> bool {
        self.pausing = matches!(self.state, State::Working(_));
        self.pausing
    }

    pub fn proceed(&mut self) -> Option<String> {
        if self.state != State::Paused {
            return None;
        }
        self.state = State::Working(None);
        if let Some(turn) = self
            .turns
            .last_mut()
            .filter(|turn| turn.voice == Voice::Agent)
        {
            turn.text.push_str("\n\n");
        }
        Some(PROCEED.to_owned())
    }

    pub fn halt(&mut self) {
        self.asks.clear();
        self.pausing = false;
        self.state = State::Idle;
    }

    pub fn fail(&mut self, why: String) {
        self.asks.clear();
        self.fault = Some(why);
        self.pausing = false;
        self.state = State::Idle;
    }

    pub fn resume(&mut self) -> Option<String> {
        if self.idle() { self.next() } else { None }
    }

    fn again(&self) -> Option<String> {
        let (last, past) = self.turns.split_last()?;
        Some(match last.voice {
            Voice::User => recall(past, &last.text),
            Voice::Agent => recall(&self.turns, PROCEED),
        })
    }

    fn waiting(&self) -> bool {
        matches!(self.state, State::Waiting(_))
    }

    fn equip(&mut self, step: &Step) {
        if !step.tool() {
            return;
        }
        let last = self.turns.last_mut();
        let last = last.filter(|turn| turn.voice == Voice::Agent && self.waking.is_none());
        let tools = last.map_or(&mut self.tools, |turn| &mut turn.tools);
        tools.push(step.clone());
    }

    pub fn tools(&self) -> &[Step] {
        &self.tools
    }

    fn advance(&mut self, step: Step) {
        if !self.waiting() {
            self.state = State::Working(Some(step));
        }
    }

    fn errand(&mut self, id: String, news: News) {
        let known = self.errands.iter_mut().find(|errand| errand.id == id);
        match (known, news) {
            (Some(errand), news) => {
                if matches!(news, News::Ended(_)) {
                    self.ended = Some(errand.topic);
                }
                errand.hear(news);
            }
            (None, News::Began(title)) => {
                if let Some(turn) = self.turns.last() {
                    self.errands.push(Errand::new(id, title, turn.topic));
                }
            }
            _ => {}
        }
    }

    fn wake(&mut self) {
        let ended = self.ended.take();
        if self.idle() || self.state == State::Paused {
            self.waking = ended.or(self.turns.last().map(|turn| turn.topic));
            self.pausing = false;
            self.state = State::Working(None);
        }
    }

    fn next(&mut self) -> Option<String> {
        self.state = State::Idle;
        let queued = self.queue.pop_front()?;
        Some(self.begin(queued))
    }

    fn begin(&mut self, Queued { text, topic }: Queued) -> String {
        self.fault = None;
        self.pausing = false;
        self.waking = None;
        self.tools.clear();
        let sent = self.place(&text, topic);
        let topic = topic.unwrap_or_else(Uuid::now_v7);
        self.turns.push(Turn::new(topic, Voice::User, text));
        self.state = State::Working(None);
        sent
    }

    fn place(&self, text: &str, topic: Option<Uuid>) -> String {
        let Some(last) = self.turns.last() else {
            return text.to_owned();
        };
        match topic {
            Some(topic) if topic == last.topic => text.to_owned(),
            Some(topic) => {
                let first = self.turns.iter().find(|turn| turn.topic == topic);
                let name = first.map(|turn| head::cut(&turn.text, NAME));
                let name = name.unwrap_or_default().replace('\n', " ");
                format!("[about] Voltando ao tópico que começou com: {name}\n\n{text}")
            }
            None => format!("[about] Novo tópico na mesma sessão.\n\n{text}"),
        }
    }

    fn reply(&mut self) -> &mut String {
        let waking = self.waking.take();
        let last = self.turns.last();
        if waking.is_some() || last.is_none_or(|turn| turn.voice != Voice::Agent) {
            let topic = waking.or(last.map(|turn| turn.topic));
            let topic = topic.unwrap_or_else(Uuid::now_v7);
            let mut turn = Turn::new(topic, Voice::Agent, String::new());
            turn.tools = std::mem::take(&mut self.tools);
            self.turns.push(turn);
        }
        let last = self.turns.len() - 1;
        &mut self.turns[last].text
    }
}
