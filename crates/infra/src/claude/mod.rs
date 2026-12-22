mod command;
mod reader;
mod talk;
mod wire;

use about_core::agent::{Agent, Brief, Effort, Fault, Mode, Offer, Sink, Talk};

pub use reader::Reader;

pub struct Claude;

impl Agent for Claude {
    fn name(&self) -> &'static str {
        "Claude"
    }

    fn offer(&self) -> Offer {
        Offer {
            models: ["opus", "fable", "sonnet", "haiku"]
                .map(str::to_owned)
                .to_vec(),
            efforts: vec![
                Effort::Low,
                Effort::Medium,
                Effort::High,
                Effort::Extra,
                Effort::Max,
            ],
            modes: vec![Mode::Plan, Mode::Ask, Mode::Edit, Mode::Auto],
        }
    }

    fn open(&self, brief: &Brief, sink: Sink) -> Result<Box<dyn Talk>, Fault> {
        Ok(Box::new(talk::Pipe::open(command::build(brief), sink)?))
    }
}
