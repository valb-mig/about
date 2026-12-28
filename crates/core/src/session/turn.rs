use std::time::{SystemTime, UNIX_EPOCH};

use uuid::Uuid;

use crate::agent::{Engine, Step};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    User,
    Agent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub topic: Uuid,
    pub voice: Voice,
    pub text: String,
    pub cuts: Vec<usize>,
    pub at: u64,
    pub agent: Option<String>,
    pub engine: Option<Engine>,
    pub tools: Vec<Step>,
    pub mark: Option<String>,
}

impl Turn {
    pub fn new(topic: Uuid, voice: Voice, text: String) -> Self {
        Self {
            topic,
            voice,
            text,
            cuts: Vec::new(),
            at: now(),
            agent: None,
            engine: None,
            tools: Vec::new(),
            mark: None,
        }
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_secs())
        .unwrap_or_default()
}
