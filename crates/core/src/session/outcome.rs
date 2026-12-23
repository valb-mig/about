use uuid::Uuid;

use super::{Session, Voice};

const CUT: &str = "a resposta foi interrompida";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Pending,
    Answered(String),
    Failed(String),
}

impl Session {
    pub fn outcome(&self, topic: Uuid, text: &str, from: usize) -> Outcome {
        let since = &self.turns[from.min(self.turns.len())..];
        let asked = since.iter().position(|turn| {
            turn.voice == Voice::User && turn.topic == topic && turn.text == text.trim()
        });
        let Some(asked) = asked else {
            return Outcome::Pending;
        };
        let rest = &since[asked + 1..];
        let next = rest.iter().position(|turn| turn.voice == Voice::User);
        if next.is_none() && !self.idle() {
            return Outcome::Pending;
        }
        if next.is_none()
            && let Some(fault) = self.fault()
        {
            return Outcome::Failed(fault.to_owned());
        }
        if self.left(topic) {
            return Outcome::Failed(CUT.to_owned());
        }
        let replies = rest[..next.unwrap_or(rest.len())].iter();
        let replies = replies.map(|turn| turn.text.trim()).collect::<Vec<_>>();
        Outcome::Answered(replies.join("\n\n"))
    }
}
