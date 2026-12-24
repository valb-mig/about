use std::env;
use std::path::PathBuf;

use crate::os;

pub fn find(name: &str, places: &[&str]) -> PathBuf {
    seek(name, places).unwrap_or_else(|| name.into())
}

pub fn seek(name: &str, places: &[&str]) -> Option<PathBuf> {
    let home = env::home_dir().unwrap_or_default();
    let path = env::var_os("PATH").unwrap_or_default();
    let own = places.iter().map(|place| home.join(place));
    let mut folders = own.chain(env::split_paths(&path));
    folders.find_map(|folder| {
        let files = os::files(name).into_iter();
        files
            .map(|file| folder.join(file))
            .find(|path| path.is_file())
    })
}
