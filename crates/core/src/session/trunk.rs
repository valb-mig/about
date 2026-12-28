use uuid::Uuid;

use super::{Head, Turn, Voice};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trunk {
    pub session: Uuid,
    pub title: String,
    pub turns: usize,
    pub mark: Option<String>,
}

impl Head {
    pub fn fork(&self, turns: &[Turn]) -> Option<Self> {
        let last = turns.last().filter(|_| self.origin.is_none())?;
        let mut head = Self {
            tuning: self.tuning.clone(),
            attached: self.attached.clone(),
            hidden: self.hidden.clone(),
            warned: self.warned,
            contexts: self.contexts.clone(),
            seed: last.mark.as_ref().and(self.root()).cloned(),
            ..Self::new(self.folder)
        };
        head.note(last);
        head.title.clone_from(&self.title);
        head.trunk = Some(Trunk {
            session: self.id,
            title: self.title.clone(),
            turns: turns.len(),
            mark: last.mark.clone(),
        });
        Some(head)
    }
}

impl Turn {
    pub fn trace(&self, past: &[Turn]) -> Option<String> {
        let bare = |text: &str| text.split_whitespace().collect::<String>();
        let own = bare(&self.text);
        let same = past.iter().filter(|turn| {
            turn.voice == Voice::Agent && turn.mark.is_some() && bare(&turn.text) == own
        });
        same.min_by_key(|turn| turn.at.abs_diff(self.at))?
            .mark
            .clone()
    }
}
