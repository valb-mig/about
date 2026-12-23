use std::rc::Rc;

use super::{Agent, Tuning};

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

    pub fn fit(&self, tuning: Option<&Tuning>) -> Tuning {
        let agent = self.named(tuning.map_or("", |tuning| &tuning.agent));
        Tuning {
            agent: agent.face().id.to_owned(),
            ..agent.offer().fit(tuning)
        }
    }

    pub fn swap(&self, tuning: &Tuning, agent: &str) -> Tuning {
        self.fit(Some(&Tuning {
            agent: agent.to_owned(),
            ..tuning.clone()
        }))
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
        let models = agent.offer().models;
        if !models.iter().any(|item| item == model) {
            let (name, models) = (agent.face().name, models.join(", "));
            return Err(Unknown::Model(name, model.to_owned(), models));
        }
        Ok(Tuning {
            model: model.to_owned(),
            ..tuning
        })
    }
}
