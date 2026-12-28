use std::path::PathBuf;
use std::sync::Arc;

use super::{Event, Face, Offer, Tuning};
use crate::archive::Archive;

pub type Sink = Box<dyn Fn(Event) + Send>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Start {
    New,
    Resume,
    Fork { from: String, mark: Option<String> },
}

#[derive(Clone, Debug)]
pub struct Brief {
    pub session: String,
    pub start: Start,
    pub folder: PathBuf,
    pub reach: Vec<PathBuf>,
    pub guarded: bool,
    pub tuning: Tuning,
    pub manner: String,
    pub inherit: bool,
}

impl Brief {
    pub fn suits(&self, other: &Self) -> bool {
        self.folder == other.folder
            && self.reach == other.reach
            && self.guarded == other.guarded
            && self.tuning == other.tuning
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Fault {
    #[error("{0} não está instalado")]
    Missing(&'static str),
    #[error("a conversa com o agente caiu: {0}")]
    Broken(String),
}

pub trait Agent {
    fn face(&self) -> Face;
    fn offer(&self) -> Offer;
    fn prepare(&self) {}
    fn archive(&self) -> Option<Arc<dyn Archive>> {
        None
    }
    fn open(&self, brief: &Brief, sink: Sink) -> Result<Box<dyn Talk>, Fault>;
}

pub trait Talk {
    fn send(&mut self, text: &str) -> Result<(), Fault>;
    fn stop(&mut self) -> Result<(), Fault>;
    fn end(&mut self, errand: &str) -> Result<(), Fault>;
    fn tell(&mut self, call: &str, text: &str) -> Result<(), Fault>;
    fn answer(&mut self, ask: &str, allow: bool) -> Result<(), Fault>;
}
