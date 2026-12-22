use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    User,
    Agent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub voice: Voice,
    pub text: String,
    pub at: u64,
    pub agent: Option<String>,
}

impl Turn {
    pub fn new(voice: Voice, text: String) -> Self {
        Self {
            voice,
            text,
            at: now(),
            agent: None,
        }
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_secs())
        .unwrap_or_default()
}
