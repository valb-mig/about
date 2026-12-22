use super::Step;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Text(String),
    Step(Step),
    Ask(Ask),
    Call(Call),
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Peers,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub id: String,
    pub step: Step,
    pub detail: String,
}
