mod head;
mod recall;
mod turn;

use std::collections::VecDeque;

use crate::agent::{Ask, Event, Step};

pub use head::Head;
pub use recall::recall;
pub use turn::{Turn, Voice};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Idle,
    Working(Option<Step>),
    Waiting(Ask),
}

#[derive(Debug, Default)]
pub struct Session {
    turns: Vec<Turn>,
    state: State,
    queue: VecDeque<String>,
    fault: Option<String>,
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

    pub fn queue(&self) -> impl DoubleEndedIterator<Item = &str> {
        self.queue.iter().map(String::as_str)
    }

    pub fn fault(&self) -> Option<&str> {
        self.fault.as_deref()
    }

    pub fn idle(&self) -> bool {
        self.state == State::Idle
    }

    pub fn write(&mut self, text: &str) -> Option<String> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        if self.idle() {
            return Some(self.begin(text.to_owned()));
        }
        self.queue.push_back(text.to_owned());
        None
    }

    pub fn apply(&mut self, event: Event) -> Option<String> {
        if self.idle() {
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

    pub fn fail(&mut self, why: String) {
        self.fault = Some(why);
        self.state = State::Idle;
    }

    pub fn resume(&mut self) -> Option<String> {
        if self.idle() { self.next() } else { None }
    }

    fn again(&self) -> Option<String> {
        let last = self.turns.last()?;
        (last.voice == Voice::User).then(|| recall(&self.turns[..self.turns.len() - 1], &last.text))
    }

    fn next(&mut self) -> Option<String> {
        self.state = State::Idle;
        let text = self.queue.pop_front()?;
        Some(self.begin(text))
    }

    fn begin(&mut self, text: String) -> String {
        self.fault = None;
        self.turns.push(Turn::new(Voice::User, text.clone()));
        self.state = State::Working(None);
        text
    }

    fn reply(&mut self) -> &mut String {
        if self
            .turns
            .last()
            .is_none_or(|turn| turn.voice != Voice::Agent)
        {
            self.turns.push(Turn::new(Voice::Agent, String::new()));
        }
        let last = self.turns.len() - 1;
        &mut self.turns[last].text
    }
}
