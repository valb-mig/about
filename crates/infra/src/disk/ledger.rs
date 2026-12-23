use std::fs::OpenOptions;
use std::path::Path;

use about_core::store::Kept;
use uuid::Uuid;

use super::file;

pub fn enroll(path: &Path, ids: &[Uuid]) -> Kept<Vec<usize>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut options = OpenOptions::new();
    options.create(true).append(true);
    let held = file::parent(path)
        .and_then(|()| options.open(path))
        .and_then(|file| file.lock().map(|()| file))
        .map_err(|error| file::loss(path, error))?;
    let mut lines = file::lines(path)?;
    let known = lines.len();
    for id in ids.iter().map(Uuid::to_string) {
        if !lines.contains(&id) {
            lines.push(id);
        }
    }
    file::append(path, &lines[known..])?;
    drop(held);
    let code = |id: &Uuid| {
        let id = id.to_string();
        lines.iter().position(|line| *line == id).map(|at| at + 1)
    };
    Ok(ids.iter().filter_map(code).collect())
}
