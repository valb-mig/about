use std::path::PathBuf;

use uuid::Uuid;

use super::{Link, Origin, Queued, Turn, Voice};
use crate::agent::Tuning;
use crate::context::Known;

const TITLE: usize = 48;
const EXCERPT: usize = 240;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Head {
    pub id: Uuid,
    pub title: String,
    pub folder: Option<Uuid>,
    pub origin: Option<Origin>,
    pub link: Option<Link>,
    pub tuning: Option<Tuning>,
    pub attached: Vec<PathBuf>,
    pub hidden: Vec<PathBuf>,
    pub contexts: Vec<Uuid>,
    pub known: Vec<Known>,
    pub queue: Vec<Queued>,
    pub left: Vec<Uuid>,
    pub updated: u64,
    pub excerpt: Option<(Voice, String)>,
}

impl Head {
    pub fn new(folder: Option<Uuid>) -> Self {
        Self {
            id: Uuid::now_v7(),
            title: String::new(),
            folder,
            origin: None,
            link: None,
            tuning: None,
            attached: Vec::new(),
            hidden: Vec::new(),
            contexts: Vec::new(),
            known: Vec::new(),
            queue: Vec::new(),
            left: Vec::new(),
            updated: 0,
            excerpt: None,
        }
    }

    pub fn sketch(&mut self, draft: &str) {
        self.excerpt = (!draft.is_empty()).then(|| (Voice::User, cut(draft, EXCERPT)));
    }

    pub fn drafted(&self) -> bool {
        self.title.is_empty()
    }

    pub fn note(&mut self, turn: &Turn) {
        if self.title.is_empty() && turn.voice == Voice::User {
            self.title = cut(turn.text.lines().next().unwrap_or_default(), TITLE);
        }
        self.updated = turn.at;
        self.excerpt = Some((turn.voice, cut(&turn.text, EXCERPT)));
    }
}

pub fn cut(text: &str, limit: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    let short = text.chars().take(limit).collect::<String>();
    let whole = short.rsplit_once(char::is_whitespace);
    format!(
        "{}…",
        whole.map_or(short.as_str(), |(start, _)| start.trim_end())
    )
}
