use std::env;
use std::path::Path;

pub fn short(folder: &Path) -> String {
    match env::home_dir().map(|home| folder.strip_prefix(home).map(Path::to_owned)) {
        Some(Ok(rest)) => format!("~/{}", rest.display()),
        _ => folder.display().to_string(),
    }
}
