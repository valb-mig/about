use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use about_core::store::{Kept, Loss};
use serde::Serialize;
use serde::de::DeserializeOwned;
use uuid::Uuid;

use crate::os;

pub fn list(folder: &Path) -> Kept<Vec<(Uuid, PathBuf)>> {
    let entries = match fs::read_dir(folder) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries.map_err(|error| loss(folder, error))?,
    };
    let mut found = entries
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let id = Uuid::parse_str(entry.file_name().to_str()?).ok()?;
            Some((id, entry.path()))
        })
        .collect::<Vec<_>>();
    found.sort();
    Ok(found)
}

pub fn load<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let text = fs::read_to_string(path).ok()?;
    toml::from_str(&text)
        .inspect_err(|error| eprintln!("about: {}: {error}", path.display()))
        .ok()
}

pub fn text(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

pub fn lines(path: &Path) -> Kept<Vec<String>> {
    match fs::read(path) {
        Ok(bytes) => Ok(split(&bytes)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(loss(path, error)),
    }
}

pub fn split(bytes: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    text.lines().map(str::to_owned).collect()
}

pub fn store(path: &Path, record: &impl Serialize) -> Kept<()> {
    let text = toml::to_string_pretty(record).map_err(|error| loss(path, error))?;
    save(path, &text)
}

pub fn save(path: &Path, text: impl AsRef<[u8]>) -> Kept<()> {
    let fresh = path.with_extension("new");
    parent(path)
        .and_then(|()| {
            let mut file = File::create(&fresh)?;
            file.write_all(text.as_ref())?;
            file.sync_all()?;
            fs::rename(&fresh, path)
        })
        .map_err(|error| loss(path, error))
}

pub fn append(path: &Path, lines: &[String]) -> Kept<()> {
    if lines.is_empty() {
        return Ok(());
    }
    open(path)
        .and_then(|mut file| add(&mut file, lines))
        .map_err(|error| loss(path, error))
}

pub fn open(path: &Path) -> io::Result<File> {
    parent(path)?;
    let mut options = OpenOptions::new();
    options.create(true).read(true).append(true).open(path)
}

pub fn add(file: &mut File, lines: &[String]) -> io::Result<()> {
    if lines.is_empty() {
        return Ok(());
    }
    let gap = if torn(file)? { "\n" } else { "" };
    file.write_all(format!("{gap}{}\n", lines.join("\n")).as_bytes())?;
    file.sync_data()
}

pub fn remove(path: &Path) -> Kept<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(loss(path, error)),
        _ => Ok(()),
    }
}

pub fn prune(folder: Option<&Path>) {
    if let Some(folder) = folder {
        fs::remove_dir(folder).ok();
    }
}

pub fn files(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    entries.map(|entry| entry.path()).collect()
}

pub fn shift(from: &Path, to: &Path) -> Kept<()> {
    if !from.exists() {
        return Ok(());
    }
    parent(to)
        .and_then(|()| fs::rename(from, to))
        .map_err(|error| loss(from, error))
}

fn torn(file: &mut File) -> io::Result<bool> {
    if file.metadata()?.len() == 0 {
        return Ok(false);
    }
    let mut last = [0];
    file.seek(SeekFrom::End(-1))?;
    file.read_exact(&mut last)?;
    Ok(last != *b"\n")
}

pub fn parent(path: &Path) -> io::Result<()> {
    let Some(folder) = path.parent() else {
        return Ok(());
    };
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    os::seal(&mut builder);
    builder.create(folder)
}

pub fn loss(path: &Path, why: impl ToString) -> Loss {
    Loss {
        path: path.display().to_string(),
        why: why.to_string(),
    }
}
