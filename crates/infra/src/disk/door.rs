use std::ffi::OsString;
use std::fs::{File, OpenOptions, TryLockError, remove_file};
use std::io::{self, Read as _, Write as _};
use std::net::Shutdown;
use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use super::file;

const PAUSE: Duration = Duration::from_millis(50);
const PATIENCE: Duration = Duration::from_secs(1);
const HEARD: u8 = 1;

pub enum Entry {
    First(Door),
    Passed,
    Alone,
}

pub struct Door {
    lock: File,
    bell: UnixListener,
}

impl Door {
    pub fn answer(self, open: impl Fn(Option<PathBuf>) + Send + 'static) {
        thread::spawn(move || {
            let Self { lock: _lock, bell } = self;
            for guest in bell.incoming().flatten() {
                if let Ok(folder) = hear(guest) {
                    open(folder);
                }
            }
        });
    }
}

pub fn knock(root: &Path, folder: Option<&Path>) -> Entry {
    let (path, bell) = (root.join("lock"), root.join("socket"));
    let lock = file::parent(&path).and_then(|()| {
        let mut options = OpenOptions::new();
        options.create(true).truncate(false).write(true).open(&path)
    });
    let Ok(lock) = lock else {
        return Entry::Alone;
    };
    let start = Instant::now();
    while start.elapsed() < PATIENCE {
        match lock.try_lock() {
            Ok(()) => {
                remove_file(&bell).ok();
                return match UnixListener::bind(&bell) {
                    Ok(bell) => Entry::First(Door { lock, bell }),
                    Err(_) => Entry::Alone,
                };
            }
            Err(TryLockError::WouldBlock) if ring(&bell, folder).is_ok() => return Entry::Passed,
            Err(TryLockError::WouldBlock) => thread::sleep(PAUSE),
            Err(TryLockError::Error(_)) => return Entry::Alone,
        }
    }
    Entry::Alone
}

fn ring(bell: &Path, folder: Option<&Path>) -> io::Result<()> {
    let mut host = UnixStream::connect(bell)?;
    host.set_read_timeout(Some(PATIENCE))?;
    let folder = folder.map_or(&[][..], |folder| folder.as_os_str().as_bytes());
    host.write_all(folder)?;
    host.shutdown(Shutdown::Write)?;
    host.read_exact(&mut [0])
}

fn hear(mut guest: UnixStream) -> io::Result<Option<PathBuf>> {
    guest.set_read_timeout(Some(PATIENCE))?;
    let mut folder = Vec::new();
    guest.read_to_end(&mut folder)?;
    guest.write_all(&[HEARD])?;
    let folder = PathBuf::from(OsString::from_vec(folder));
    Ok(Some(folder).filter(|folder| !folder.as_os_str().is_empty()))
}
