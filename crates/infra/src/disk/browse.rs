use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub folder: bool,
    pub size: u64,
}

pub fn browse(folder: &Path) -> io::Result<Vec<Entry>> {
    let mut entries = fs::read_dir(folder)?
        .flatten()
        .map(|entry| {
            let path = entry.path();
            let facts = fs::metadata(&path).ok();
            Entry {
                name: entry.file_name().to_string_lossy().into_owned(),
                folder: facts.as_ref().is_some_and(fs::Metadata::is_dir),
                size: facts.map_or(0, |facts| facts.len()),
                path,
            }
        })
        .collect::<Vec<_>>();
    entries.sort_by_cached_key(|entry| (!entry.folder, entry.name.to_lowercase()));
    Ok(entries)
}
