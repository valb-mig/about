use super::{Ask, Step};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    Began(String),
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
