mod command;
mod rules;
#[cfg(test)]
mod tests;

use std::env;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::thread;

use about_core::agent::{Agent, Brief, Effort, Face, Fault, Mode, Offer, Sink, Skin, Talk};

use crate::{acp, program};

pub const ID: &str = "opencode";
const NAME: &str = "opencode";
const USUAL: &str = "padrão";

pub struct OpenCode {
    program: PathBuf,
    models: Arc<OnceLock<Vec<String>>>,
}

impl OpenCode {
    pub fn installed() -> Option<Self> {
        let program = program::seek("opencode", &[".opencode/bin", ".local/bin"])?;
        Some(Self {
            program,
            models: Arc::default(),
        })
    }
}

impl Agent for OpenCode {
    fn face(&self) -> Face {
        Face {
            id: ID,
            name: NAME,
            icon: include_bytes!("../../../../assets/icons/opencode.svg"),
            light: Skin {
                tint: 0x2B2727,
                wash: 0xEFEBEA,
            },
            dark: Skin {
                tint: 0xEFEBEA,
                wash: 0x353131,
            },
        }
    }

    fn offer(&self) -> Offer {
        let known = self.models.get().into_iter().flatten().cloned();
        Offer {
            models: [USUAL.to_owned()].into_iter().chain(known).collect(),
            efforts: vec![
                Effort::Low,
                Effort::Medium,
                Effort::High,
                Effort::Extra,
                Effort::Max,
            ],
            modes: vec![Mode::Plan, Mode::Ask, Mode::Edit],
            rules: true,
            open: true,
        }
    }

    fn prepare(&self) {
        let (program, models) = (self.program.clone(), self.models.clone());
        thread::spawn(move || {
            let home = env::home_dir().unwrap_or_default();
            if let Some(found) = command::models(&program, &home) {
                models.set(found).ok();
            }
        });
    }

    fn open(&self, brief: &Brief, sink: Sink) -> Result<Box<dyn Talk>, Fault> {
        let model = Some(&brief.tuning.model).filter(|model| *model != USUAL);
        let opening = acp::Opening {
            name: NAME,
            folder: brief.folder.clone(),
            session: brief.session.clone(),
            start: brief.start.clone(),
            model: model.cloned(),
            variant: brief.tuning.effort.map(command::variant),
            mode: command::mode(brief.tuning.mode),
            manner: brief.manner.clone(),
            complaint: command::complaint,
        };
        acp::open(command::build(&self.program, brief), opening, sink)
    }
}
