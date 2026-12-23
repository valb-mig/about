use super::{News, Step};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Named(String),
    Text(String),
    Step(Step),
    Ask(Ask),
    Call(Call),
    Errand(String, News),
    Woke,
    Done,
    Stopped,
    Lost,
    Failed(String),
    Closed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub id: String,
    pub tool: Tool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tool {
    Peers,
    Propose { name: String, text: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub id: String,
    pub step: Step,
    pub detail: String,
}
