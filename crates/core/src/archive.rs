use std::path::PathBuf;

use crate::session::{Link, Turn};
use crate::store::Kept;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Past {
    pub link: Link,
    pub title: String,
    pub folder: Option<PathBuf>,
    pub at: u64,
}

pub trait Archive: Send + Sync {
    fn list(&self) -> Vec<Past>;
    fn read(&self, id: &str) -> Kept<Vec<Turn>>;
}

impl Past {
    pub fn answers(&self, search: &str) -> bool {
        let folder = self
            .folder
            .as_deref()
            .map(|folder| folder.to_string_lossy());
        let text = format!("{} {}", self.title, folder.unwrap_or_default()).to_lowercase();
        let search = search.to_lowercase();
        search.split_whitespace().all(|word| text.contains(word))
    }

    pub fn inside(&self, folders: &[PathBuf]) -> bool {
        let own = self.folder.as_ref();
        own.is_some_and(|own| folders.iter().any(|folder| own.starts_with(folder)))
    }
}
