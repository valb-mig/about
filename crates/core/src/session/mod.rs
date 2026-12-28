mod aside;
mod errand;
mod head;
mod link;
mod origin;
mod outcome;
mod recall;
mod topic;
mod trunk;
mod turn;

use std::collections::VecDeque;

use uuid::Uuid;

use crate::agent::{Ask, End, Engine, Event, Kind, News, Step, Tuning};

pub use aside::gist;
pub use errand::Errand;
pub use head::Head;
pub use link::Link;
pub use origin::Origin;
pub use outcome::Outcome;
pub use recall::recall;
pub use topic::{Topic, topics};
pub use trunk::Trunk;
pub use turn::{Turn, Voice};

const NAME: usize = 80;
const FULL: &str = "A conversa com o agente encheu";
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
    pub topic: Uuid,
}

impl Queued {
    fn new(text: &str, topic: Option<Uuid>) -> Option<Self> {
        let text = text.trim();
        (!text.is_empty()).then(|| Self {
            text: text.to_owned(),
            topic: topic.unwrap_or_else(Uuid::now_v7),
        })
    }
}

#[derive(Debug, Default)]
pub struct Session {
    turns: Vec<Turn>,
    state: State,
    queue: VecDeque<Queued>,
    held: Option<usize>,
    fault: Option<String>,
    pausing: bool,
    asks: VecDeque<Ask>,
    errands: Vec<Errand>,
    ended: Option<Uuid>,
    waking: Option<Uuid>,
    left: Vec<Uuid>,
    tools: Vec<Step>,
    agent: Option<String>,
    engine: Option<Engine>,
}

impl Session {
    pub fn restore(turns: Vec<Turn>, queue: Vec<Queued>, left: Vec<Uuid>) -> Self {
        Self {
            turns,
            queue: queue.into(),
            left,
            ..Self::default()
        }
    }

    pub fn settled(&self) -> &[Turn] {
        match self.turns.split_last() {
            Some((last, rest)) if !self.idle() && last.voice == Voice::Agent => rest,
            _ => &self.turns,
        }
    }

    pub fn agent(&self) -> Option<&str> {
        self.agent.as_deref()
    }

    pub fn engine(&self) -> Option<&Engine> {
        self.engine.as_ref()
    }

    pub fn lead(&mut self, tuning: &Tuning) {
        self.agent = Some(tuning.agent.clone());
        self.engine = Some(tuning.engine());
    }

    pub fn speaking(&self) -> bool {
        let last = self.turns.last();
        let mine = last.is_some_and(|turn| turn.voice == Voice::Agent);
        mine && !self.idle() && self.waking.is_none()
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

    pub fn left(&self, topic: Uuid) -> bool {
        self.left.contains(&topic) && !self.queued(topic)
    }

    pub fn queued(&self, topic: Uuid) -> bool {
        self.queue.iter().any(|queued| queued.topic == topic)
    }

    pub fn began(&self, topic: Uuid) -> bool {
        self.turns.iter().any(|turn| turn.topic == topic)
    }

    pub fn unfinished(&self) -> Vec<Uuid> {
        let now = self.current().filter(|_| !self.idle());
        let now = now.filter(|topic| !self.left.contains(topic));
        self.left.iter().copied().chain(now).collect()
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
        let queued = Queued::new(text, topic)?;
        if self.free() {
            return Some(self.begin(queued));
        }
        self.queue.push_back(queued);
        None
    }

    pub fn hold(&mut self, text: &str, topic: Option<Uuid>) -> Option<Uuid> {
        let queued = Queued::new(text, topic)?;
        let topic = queued.topic;
        self.held = Some(self.queue.len());
        self.queue.push_back(queued);
        Some(topic)
    }

    pub fn held(&self) -> Option<usize> {
        self.held
    }

    pub fn holding(&self, topic: Uuid) -> bool {
        let held = self.held.and_then(|index| self.queue.get(index));
        held.is_some_and(|queued| queued.topic == topic)
    }

    pub fn release(&mut self) -> Option<String> {
        let index = self.held.take()?;
        if !self.free() {
            return None;
        }
        let queued = self.withdraw(index)?;
        Some(self.begin(queued))
    }

    pub fn withdraw(&mut self, index: usize) -> Option<Queued> {
        let queued = self.queue.remove(index)?;
        let held = self.held.filter(|held| *held != index);
        self.held = held.map(|held| held - usize::from(held > index));
        Some(queued)
    }

    pub fn free(&self) -> bool {
        self.idle() || self.state == State::Paused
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
        let ending = matches!(
            event,
            Event::Done | Event::Stopped | Event::Full | Event::Failed(_)
        );
        if ending || matches!(event, Event::Closed | Event::Lost) {
            self.asks.clear();
        }
        if self.free() {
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
            Event::Mark(mark) => {
                let last = self.turns.last_mut();
                if let Some(turn) = last.filter(|turn| turn.voice == Voice::Agent) {
                    turn.mark = Some(mark);
                }
            }
            Event::Ask(ask) if self.waiting() => self.asks.push_back(ask),
            Event::Ask(ask) => self.state = State::Waiting(ask),
            Event::Done => return self.next(),
            Event::Named(_)
            | Event::Call(_)
            | Event::Errand(..)
            | Event::Woke
            | Event::Used(_)
            | Event::Room(_) => {}
            Event::Stopped if std::mem::take(&mut self.pausing) => self.state = State::Paused,
            Event::Stopped => self.state = State::Idle,
            Event::Lost => return self.again(),
            Event::Full => {
                self.fault = Some(FULL.to_owned());
                self.halt();
            }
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
        self.tidy();
    }

    fn tidy(&mut self) {
        self.errands
            .retain(|errand| errand.kind == Kind::Agent || errand.running());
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

    pub fn retake(&mut self, topic: Uuid) -> Option<String> {
        self.write(PROCEED, Some(topic))
    }

    pub fn dismiss(&mut self, topic: Uuid) {
        self.left.retain(|item| *item != topic);
    }

    pub fn leave(&mut self) {
        self.left = self.unfinished();
        self.halt();
    }

    pub fn halt(&mut self) {
        self.asks.clear();
        self.pausing = false;
        self.state = State::Idle;
    }

    pub fn fail(&mut self, why: String) {
        self.fault = Some(why);
        self.leave();
    }

    pub fn resume(&mut self, topic: Uuid) -> Option<String> {
        let mut queue = self.queue.iter().filter(|_| self.idle());
        let index = queue.position(|queued| queued.topic == topic)?;
        let queued = self.withdraw(index)?;
        Some(self.begin(queued))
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
        let tools = last.map_or(&mut self.tools, |turn| {
            turn.cut();
            &mut turn.tools
        });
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
                self.tidy();
            }
            (None, News::Began(kind, title)) => {
                if let Some(turn) = self.turns.last() {
                    self.errands.push(Errand::new(id, kind, title, turn.topic));
                }
            }
            _ => {}
        }
    }

    fn wake(&mut self) {
        let ended = self.ended.take();
        if self.free() {
            self.waking = ended.or(self.turns.last().map(|turn| turn.topic));
            self.pausing = false;
            self.state = State::Working(None);
        }
    }

    fn next(&mut self) -> Option<String> {
        self.state = State::Idle;
        if self.held == Some(0) {
            return None;
        }
        let queued = self.withdraw(0)?;
        Some(self.begin(queued))
    }

    fn current(&self) -> Option<Uuid> {
        self.waking.or(self.turns.last().map(|turn| turn.topic))
    }

    fn begin(&mut self, Queued { text, topic }: Queued) -> String {
        self.left = self.unfinished();
        self.fault = None;
        self.pausing = false;
        self.waking = None;
        self.tools.clear();
        let sent = self.place(&text, topic);
        self.dismiss(topic);
        self.turns.push(Turn::new(topic, Voice::User, text));
        self.state = State::Working(None);
        sent
    }

    fn place(&self, text: &str, topic: Uuid) -> String {
        let Some(last) = self.turns.last() else {
            return text.to_owned();
        };
        if topic == last.topic {
            return text.to_owned();
        }
        let rest = self.apart(last.topic);
        if self.began(topic) {
            let name = self.name(topic);
            format!("[about] Voltando ao tópico que começou com: {name}{rest}\n\n{text}")
        } else {
            format!("[about] Novo tópico na mesma sessão.{rest}\n\n{text}")
        }
    }

    fn apart(&self, topic: Uuid) -> String {
        if !self.left.contains(&topic) {
            return String::new();
        }
        let name = self.name(topic);
        format!(
            "\n[about] O trabalho do tópico anterior foi interrompido e continua pendente lá. Não o retome aqui: responda só à mensagem abaixo. Ele começou com: {name}"
        )
    }

    fn name(&self, topic: Uuid) -> String {
        let first = self.turns.iter().find(|turn| turn.topic == topic);
        let name = first.map(|turn| head::cut(&turn.text, NAME));
        name.unwrap_or_default().replace('\n', " ")
    }

    fn reply(&mut self) -> &mut String {
        let waking = self.waking.take();
        let last = self.turns.last();
        if waking.is_some() || last.is_none_or(|turn| turn.voice != Voice::Agent) {
            let topic = waking.or(last.map(|turn| turn.topic));
            let topic = topic.unwrap_or_else(Uuid::now_v7);
            let mut turn = Turn::new(topic, Voice::Agent, String::new());
            turn.tools = std::mem::take(&mut self.tools);
            turn.agent.clone_from(&self.agent);
            turn.engine.clone_from(&self.engine);
            self.turns.push(turn);
        }
        let last = self.turns.len() - 1;
        &mut self.turns[last].text
    }
}
