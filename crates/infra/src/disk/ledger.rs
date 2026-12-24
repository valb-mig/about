use std::io::{self, Read as _};
use std::path::Path;

use about_core::store::Kept;
use uuid::Uuid;

use super::file;

pub fn enroll(path: &Path, ids: &[Uuid]) -> Kept<Vec<usize>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    write(path, ids).map_err(|error| file::loss(path, error))
}

fn write(path: &Path, ids: &[Uuid]) -> io::Result<Vec<usize>> {
    let mut held = file::open(path)?;
    held.lock()?;
    let mut bytes = Vec::new();
    held.read_to_end(&mut bytes)?;
    let mut lines = file::split(&bytes);
    let known = lines.len();
    for id in ids.iter().map(Uuid::to_string) {
        if !lines.contains(&id) {
            lines.push(id);
        }
    }
    file::add(&mut held, &lines[known..])?;
    drop(held);
    let code = |id: &Uuid| {
        let id = id.to_string();
        lines.iter().position(|line| *line == id).map(|at| at + 1)
    };
    Ok(ids.iter().filter_map(code).collect())
}
