use std::path::PathBuf;

use uuid::Uuid;

use super::{Link, Origin, Queued, Trunk, Turn, Voice};
use crate::agent::{Load, Tuning};
use crate::archive::Past;
use crate::context::Known;

const TITLE: usize = 48;
const EXCERPT: usize = 240;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Head {
    pub id: Uuid,
    pub title: String,
    pub folder: Option<Uuid>,
    pub origin: Option<Origin>,
    pub trunk: Option<Trunk>,
    pub link: Option<Link>,
    pub seed: Option<Link>,
    pub after: Option<Uuid>,
    pub load: Load,
    pub tuning: Option<Tuning>,
    pub attached: Vec<PathBuf>,
    pub hidden: Vec<PathBuf>,
    pub warned: bool,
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
            trunk: None,
            link: None,
            seed: None,
            after: None,
            load: Load::default(),
            tuning: None,
            attached: Vec::new(),
            hidden: Vec::new(),
            warned: false,
            contexts: Vec::new(),
            known: Vec::new(),
            queue: Vec::new(),
            left: Vec::new(),
            updated: 0,
            excerpt: None,
        }
    }

    pub fn import(past: &Past, turns: &[Turn]) -> Self {
        let mut head = Self {
            title: cut(&past.title, TITLE),
            seed: Some(past.link.clone()),
            attached: past.folder.iter().cloned().collect(),
            ..Self::new(None)
        };
        turns.iter().for_each(|turn| head.note(turn));
        head
    }

    pub fn next(&self) -> Self {
        Self {
            after: Some(self.id),
            tuning: self.tuning.clone(),
            attached: self.attached.clone(),
            hidden: self.hidden.clone(),
            warned: self.warned,
            contexts: self.contexts.clone(),
            ..Self::new(self.folder)
        }
    }

    pub fn root(&self) -> Option<&Link> {
        self.link.as_ref().or(self.seed.as_ref())
    }

    pub fn links(&self) -> impl Iterator<Item = &Link> {
        let origin = self.origin.as_ref().and_then(|origin| origin.link.as_ref());
        self.link.iter().chain(&self.seed).chain(origin)
    }

    pub fn sketch(&mut self, draft: &str) {
        self.excerpt = (!draft.is_empty()).then(|| (Voice::User, cut(draft, EXCERPT)));
    }

    pub fn drafted(&self) -> bool {
        self.title.is_empty()
    }

    pub fn note(&mut self, turn: &Turn) {
        let borrowed = self.trunk.as_ref().map(|trunk| &trunk.title) == Some(&self.title);
        if (borrowed || self.title.is_empty()) && turn.voice == Voice::User {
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
