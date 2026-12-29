use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path);
    name.push(suffix);
    name.into()
}

pub fn swap(pairs: &[(PathBuf, PathBuf)]) -> io::Result<()> {
    let fresh = |place: &Path| beside(place, ".new");
    let old = |place: &Path| beside(place, ".old");
    let staged = pairs.iter().try_for_each(|(from, place)| {
        if let Some(folder) = place.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::copy(from, fresh(place)).map(|_| ())
    });
    let mut moved = Vec::new();
    let done = staged.and_then(|()| {
        pairs.iter().try_for_each(|(_, place)| {
            let had = place.exists();
            if had {
                fs::rename(place, old(place))?;
            }
            moved.push((place, had));
            fs::rename(fresh(place), place)
        })
    });
    if done.is_err() {
        for (place, had) in moved.into_iter().rev() {
            if had {
                fs::rename(old(place), place).ok();
            } else {
                fs::remove_file(place).ok();
            }
        }
    }
    for (_, place) in pairs {
        fs::remove_file(fresh(place)).ok();
        fs::remove_file(old(place)).ok();
    }
    done
}

#[cfg(test)]
mod tests {
    use std::env::temp_dir;

    use uuid::Uuid;

    use super::*;

    fn room() -> PathBuf {
        let room = temp_dir().join(format!("about-swap-{}", Uuid::now_v7()));
        fs::create_dir_all(&room).unwrap();
        for name in ["a", "b"] {
            fs::write(room.join(name), format!("{name} novo")).unwrap();
        }
        fs::create_dir(room.join("bin")).unwrap();
        fs::write(room.join("bin/a"), "a velho").unwrap();
        room
    }

    fn names(folder: &Path) -> Vec<String> {
        let found = fs::read_dir(folder).unwrap().flatten();
        let names = found.map(|entry| entry.file_name().into_string().unwrap());
        let mut names = names.collect::<Vec<_>>();
        names.sort();
        names
    }

    #[test]
    fn every_file_changes_and_nothing_is_left_behind() {
        let room = room();
        let pairs = [
            (room.join("a"), room.join("bin/a")),
            (room.join("b"), room.join("bin/b")),
        ];
        swap(&pairs).unwrap();
        assert_eq!(fs::read_to_string(room.join("bin/a")).unwrap(), "a novo");
        assert_eq!(names(&room.join("bin")), ["a", "b"]);
        fs::remove_dir_all(room).unwrap();
    }

    #[test]
    fn a_failure_halfway_brings_the_old_files_back() {
        let room = room();
        fs::create_dir_all(room.join("bin/b.old/cheia")).unwrap();
        fs::create_dir(room.join("bin/b")).unwrap();
        let pairs = [
            (room.join("a"), room.join("bin/a")),
            (room.join("b"), room.join("bin/b")),
        ];
        assert!(swap(&pairs).is_err());
        assert_eq!(fs::read_to_string(room.join("bin/a")).unwrap(), "a velho");
        assert!(room.join("bin/b").is_dir());
        assert!(!names(&room.join("bin")).contains(&"b.new".into()));
        fs::remove_dir_all(room).unwrap();
    }

    #[test]
    fn a_file_that_is_not_there_changes_nothing() {
        let room = room();
        let pairs = [
            (room.join("a"), room.join("bin/a")),
            (room.join("sumiu"), room.join("bin/b")),
        ];
        assert!(swap(&pairs).is_err());
        assert_eq!(names(&room.join("bin")), ["a"]);
        assert_eq!(fs::read_to_string(room.join("bin/a")).unwrap(), "a velho");
        fs::remove_dir_all(room).unwrap();
    }
}
