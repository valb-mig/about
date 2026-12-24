use uuid::Uuid;

use super::{Head, Link};

const INTRO: &str = "[about] Esta é uma subsessão temporária, com uma cópia da conversa principal, que segue em outro lugar. Não continue o trabalho dela: só responda aqui.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    pub session: Uuid,
    pub topic: Uuid,
    pub passage: String,
    pub link: Option<Link>,
}

impl Origin {
    pub fn intro(&self) -> String {
        if self.passage.is_empty() {
            return INTRO.to_owned();
        }
        let passage = self.passage.replace('\n', "\n> ");
        format!("{INTRO} O usuário fala deste trecho:\n> {passage}")
    }
}

impl Head {
    pub fn branch(&self, topic: Uuid, passage: &str) -> Option<Self> {
        if self.origin.is_some() {
            return None;
        }
        Some(Self {
            tuning: self.tuning.clone(),
            attached: self.attached.clone(),
            warned: self.warned,
            contexts: self.contexts.clone(),
            known: self.known.clone(),
            origin: Some(Origin {
                session: self.id,
                topic,
                passage: passage.trim().to_owned(),
                link: Some(self.root()?.clone()),
            }),
            ..Self::new(None)
        })
    }

    pub fn within(&self, session: Uuid) -> bool {
        let origin = self.origin.as_ref();
        origin.is_some_and(|origin| origin.session == session)
    }
}
