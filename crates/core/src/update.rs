use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

const HEAD: &str = "## Mudanças";
const NEW: &str = "### Novo";
const FIXED: &str = "### Corrigido";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u32, pub u32, pub u32);

impl Version {
    pub fn read(text: &str) -> Option<Self> {
        let text = text.trim();
        let mut parts = text.strip_prefix('v').unwrap_or(text).split('.');
        let mut next = || parts.next()?.parse().ok();
        let version = Self(next()?, next()?, next()?);
        parts.next().is_none().then_some(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Notes {
    pub new: Vec<String>,
    pub fixed: Vec<String>,
}

impl Notes {
    pub fn read(text: &str) -> Self {
        let mut notes = Self::default();
        let mut lines = text.lines().map(str::trim);
        if !lines.any(|line| line == HEAD) {
            return notes;
        }
        let mut into = None;
        for line in lines.take_while(|line| !line.starts_with("## ")) {
            match line {
                NEW => into = Some(&mut notes.new),
                FIXED => into = Some(&mut notes.fixed),
                _ if line.starts_with("### ") => into = None,
                _ => {
                    if let (Some(list), Some(item)) = (&mut into, line.strip_prefix("- ")) {
                        list.push(item.to_owned());
                    }
                }
            }
        }
        notes
    }

    pub fn is_empty(&self) -> bool {
        self.new.is_empty() && self.fixed.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
    pub digest: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    pub page: String,
    pub notes: Notes,
    pub assets: Vec<Asset>,
}

impl Release {
    pub fn asset(&self, name: &str) -> Option<&Asset> {
        self.assets.iter().find(|asset| asset.name == name)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Own(&'static str),
    Command(&'static str),
    Page,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub ran: Option<Version>,
    pub later: Option<Version>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Slip {
    #[error("Não deu para baixar. Confira a internet e tente de novo.")]
    Fetch,
    #[error("O arquivo baixado não é o que o GitHub publicou, então foi apagado.")]
    Digest,
    #[error("Não deu para trocar os arquivos. A versão anterior continua instalada.")]
    Apply,
    #[error("")]
    Halted,
}

pub trait Supply: Send + Sync {
    fn way(&self) -> Way;
    fn releases(&self) -> Vec<Release>;
    fn fetch(
        &self,
        asset: &Asset,
        told: &dyn Fn(u64),
        halted: &AtomicBool,
    ) -> Result<PathBuf, Slip>;
    fn apply(&self, file: &Path) -> Result<(), Slip>;
    fn sweep(&self);
}
