use uuid::Uuid;

use crate::agent::{Ask, End, Kind, News, Step};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Errand {
    pub id: String,
    pub kind: Kind,
    pub title: String,
    pub topic: Uuid,
    pub step: Option<Step>,
    pub asks: Vec<Ask>,
    pub end: Option<End>,
}

impl Errand {
    pub fn new(id: String, kind: Kind, title: String, topic: Uuid) -> Self {
        Self {
            id,
            kind,
            title,
            topic,
            step: None,
            asks: Vec::new(),
            end: None,
        }
    }

    pub fn running(&self) -> bool {
        self.end.is_none()
    }

    pub fn hear(&mut self, news: News) {
        match news {
            News::Began(_, title) => self.title = title,
            News::Step(step) => self.step = Some(step),
            News::Ask(ask) => self.asks.push(ask),
            News::Ended(end) => self.finish(end),
        }
    }

    pub fn finish(&mut self, end: End) {
        self.asks.clear();
        self.end = Some(end);
    }
}
