use uuid::Uuid;

use crate::agent::Tuning;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub id: Uuid,
    pub name: String,
    pub manner: String,
    pub tint: usize,
    pub inherit: bool,
    pub tuning: Option<Tuning>,
}

impl Profile {
    pub fn new(name: &str, tint: usize) -> Self {
        Self {
            id: Uuid::now_v7(),
            name: name.to_owned(),
            manner: String::new(),
            tint,
            inherit: false,
            tuning: None,
        }
    }
}
