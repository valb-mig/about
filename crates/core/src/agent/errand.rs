use super::{Ask, Step};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Agent,
    Process,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    Began(Kind, String),
    Step(Step),
    Ask(Ask),
    Ended(End),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    Done(String),
    Stopped,
    Failed(String),
}
