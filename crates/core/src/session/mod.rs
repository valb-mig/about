mod head;
mod recall;
mod topic;
mod turn;

use std::collections::VecDeque;

use uuid::Uuid;

use crate::agent::{Ask, Event, Step};

pub use head::Head;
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

    pub fn queue(&self) -> &VecDeque<Queued> {
        &self.queue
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
        if self.idle() || self.state == State::Paused {
            return None;
        }
        match event {
            Event::Text(text) => {
                self.reply().push_str(&text);
                self.state = State::Working(Some(Step::Write));
            }
            Event::Step(step) => self.state = State::Working(Some(step)),
            Event::Ask(ask) => self.state = State::Waiting(ask),
            Event::Done => return self.next(),
            Event::Call(_) => {}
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
        self.state = State::Working(None);
        if ask.step == Step::Plan {
            let reply = self.reply();
            if !reply.is_empty() {
                reply.push_str("\n\n");
            }
            reply.push_str(&ask.detail);
            reply.push_str("\n\n");
        }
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
        self.pausing = false;
        self.state = State::Idle;
    }

    pub fn fail(&mut self, why: String) {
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

    fn next(&mut self) -> Option<String> {
        self.state = State::Idle;
        let queued = self.queue.pop_front()?;
        Some(self.begin(queued))
    }

    fn begin(&mut self, Queued { text, topic }: Queued) -> String {
        self.fault = None;
        self.pausing = false;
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
        if self
            .turns
            .last()
            .is_none_or(|turn| turn.voice != Voice::Agent)
        {
            let topic = self
                .turns
                .last()
                .map_or_else(Uuid::now_v7, |turn| turn.topic);
            self.turns
                .push(Turn::new(topic, Voice::Agent, String::new()));
        }
        let last = self.turns.len() - 1;
        &mut self.turns[last].text
    }
}
