mod archive;
mod command;
mod reader;
mod talk;
mod transcript;
mod wire;

use std::env;
use std::path::PathBuf;
use std::sync::Arc;

use about_core::agent::{Agent, Brief, Effort, Face, Fault, Mode, Offer, Sink, Skin, Talk};

pub use archive::Archive;
pub use reader::Reader;

use crate::pipe::Pipe;

pub const ID: &str = "claude";

pub struct Claude;

impl Agent for Claude {
    fn face(&self) -> Face {
        Face {
            id: ID,
            name: "Claude",
            icon: include_bytes!("../../../../assets/icons/claude.svg"),
            light: Skin {
                tint: 0xC15F3C,
                wash: 0xFAECE6,
            },
            dark: Skin {
                tint: 0xD97757,
                wash: 0x3A2B22,
            },
        }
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
            rules: true,
            open: false,
        }
    }

    fn archive(&self) -> Option<Arc<dyn about_core::archive::Archive>> {
        let own = env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from);
        let root = own.or_else(|| Some(env::home_dir()?.join(".claude")))?;
        Some(Arc::new(Archive::new(root.join("projects"))))
    }

    fn open(&self, brief: &Brief, sink: Sink) -> Result<Box<dyn Talk>, Fault> {
        let mut reader = Reader::default();
        reader.start();
        let command = command::build(brief);
        Ok(Box::new(Pipe::open(command, "Claude Code", reader, sink)?))
    }
}
