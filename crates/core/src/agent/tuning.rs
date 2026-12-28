#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effort {
    Low,
    Medium,
    High,
    Extra,
    Max,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Plan,
    Ask,
    Edit,
    Auto,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tuning {
    pub agent: String,
    pub model: String,
    pub effort: Option<Effort>,
    pub mode: Mode,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Engine {
    pub model: String,
    pub effort: Option<Effort>,
}

impl Tuning {
    pub fn engine(&self) -> Engine {
        Engine {
            model: self.model.clone(),
            effort: self.effort,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub models: Vec<String>,
    pub efforts: Vec<Effort>,
    pub modes: Vec<Mode>,
    pub rules: bool,
    pub open: bool,
}

impl Offer {
    pub fn fit(&self, tuning: Option<&Tuning>) -> Tuning {
        let standard = self.standard();
        let Some(tuning) = tuning else {
            return standard;
        };
        Tuning {
            agent: tuning.agent.clone(),
            model: if self.takes(&tuning.model) {
                tuning.model.clone()
            } else {
                standard.model
            },
            effort: tuning
                .effort
                .filter(|effort| self.efforts.contains(effort))
                .or(standard.effort),
            mode: if self.modes.contains(&tuning.mode) {
                tuning.mode
            } else {
                standard.mode
            },
        }
    }

    pub fn takes(&self, model: &str) -> bool {
        let known = self.models.iter().any(|item| item == model);
        known || (self.open && !model.is_empty())
    }

    fn standard(&self) -> Tuning {
        let effort = [Effort::High]
            .into_iter()
            .find(|effort| self.efforts.contains(effort))
            .or_else(|| self.efforts.first().copied());
        Tuning {
            agent: String::new(),
            model: self.models.first().cloned().unwrap_or_default(),
            effort,
            mode: Mode::Ask,
        }
    }
}
