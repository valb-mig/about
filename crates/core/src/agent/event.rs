use super::Step;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Text(String),
    Step(Step),
    Ask(Ask),
    Done,
    Stopped,
    Lost,
    Failed(String),
    Closed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub id: String,
    pub step: Step,
    pub detail: String,
}
