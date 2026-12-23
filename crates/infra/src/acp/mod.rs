mod bridge;
mod reader;
mod talk;
#[cfg(test)]
mod tests;
mod tool;
mod wire;

use std::path::PathBuf;

use about_core::agent::Start;

pub use bridge::bridge;
pub use reader::Reader;
pub use talk::open;

pub struct Opening {
    pub name: &'static str,
    pub folder: PathBuf,
    pub session: String,
    pub start: Start,
    pub model: Option<String>,
    pub variant: Option<&'static str>,
    pub mode: &'static str,
    pub manner: String,
    pub complaint: fn(&str) -> Option<String>,
}
