use std::rc::Rc;
use std::sync::Arc;

use super::{Agent, Tuning};
use crate::archive::Archive;

#[derive(Clone)]
pub struct Crew {
    first: Rc<dyn Agent>,
    others: Vec<Rc<dyn Agent>>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Unknown {
    #[error("não há agente {0}; os que existem: {1}")]
    Agent(String, String),
    #[error("{0} não tem o modelo {1}; os que tem: {2}")]
    Model(&'static str, String, String),
}

impl Crew {
    pub fn new(first: Rc<dyn Agent>, others: Vec<Rc<dyn Agent>>) -> Self {
        Self { first, others }
    }

    pub fn all(&self) -> impl Iterator<Item = &Rc<dyn Agent>> {
        [&self.first].into_iter().chain(&self.others)
    }

    pub fn find(&self, id: &str) -> Option<&Rc<dyn Agent>> {
        self.all().find(|agent| agent.face().id == id)
    }

    pub fn named(&self, id: &str) -> &Rc<dyn Agent> {
        self.find(id).unwrap_or(&self.first)
    }

    pub fn prepare(&self) {
        self.all().for_each(|agent| agent.prepare());
    }

    pub fn archives(&self) -> Vec<(&'static str, Arc<dyn Archive>)> {
        let kept = |agent: &Rc<dyn Agent>| Some((agent.face().id, agent.archive()?));
        self.all().filter_map(kept).collect()
    }

    pub fn fit(&self, tuning: Option<&Tuning>) -> Tuning {
        let agent = self.named(tuning.map_or("", |tuning| &tuning.agent));
        let id = agent.face().id;
        let mut offer = agent.offer();
        offer.open &= tuning.is_some_and(|tuning| tuning.agent == id);
        Tuning {
            agent: id.to_owned(),
            ..offer.fit(tuning)
        }
    }

    pub fn swap(&self, tuning: &Tuning, agent: &str) -> Tuning {
        if tuning.agent == agent {
            return self.fit(Some(tuning));
        }
        let agent = self.named(agent);
        let mut offer = agent.offer();
        offer.open = false;
        Tuning {
            agent: agent.face().id.to_owned(),
            ..offer.fit(Some(tuning))
        }
    }

    pub fn adjust(
        &self,
        tuning: &Tuning,
        agent: Option<&str>,
        model: Option<&str>,
    ) -> Result<Tuning, Unknown> {
        if let Some(agent) = agent.filter(|agent| self.find(agent).is_none()) {
            let ids = self.all().map(|agent| agent.face().id);
            let ids = ids.collect::<Vec<_>>().join(", ");
            return Err(Unknown::Agent(agent.to_owned(), ids));
        }
        let tuning = self.swap(tuning, agent.unwrap_or(&tuning.agent));
        let Some(model) = model else {
            return Ok(tuning);
        };
        let agent = self.named(&tuning.agent);
        let offer = agent.offer();
        if !offer.takes(model) {
            let (name, models) = (agent.face().name, offer.models.join(", "));
            return Err(Unknown::Model(name, model.to_owned(), models));
        }
        Ok(Tuning {
            model: model.to_owned(),
            ..tuning
        })
    }
}
