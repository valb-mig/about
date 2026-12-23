use uuid::Uuid;

use crate::store::Place;

pub type Reply = Box<dyn Fn(Echo) + Send>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Post {
    pub to: Target,
    pub text: String,
    pub agent: Option<String>,
    pub model: Option<String>,
    pub fresh: bool,
    pub wait: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Session(Place, Uuid),
    Thread(Place),
    Caller(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Echo {
    Sent(Place, Uuid),
    Asking,
    Answer(String),
    Lost(String),
}
