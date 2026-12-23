use std::ffi::OsString;
use std::fs::{File, OpenOptions, TryLockError, remove_file};
use std::io::{self, BufRead as _, BufReader, ErrorKind, Read as _, Write as _};
use std::net::Shutdown;
use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use about_core::post::{Echo, Post, Reply};

use super::file;
use super::letter::{EchoRecord, PostRecord};

const PAUSE: Duration = Duration::from_millis(50);
const PATIENCE: Duration = Duration::from_secs(1);
const GREETING: Duration = Duration::from_secs(3);
const STARTUP: Duration = Duration::from_secs(15);
const HEARD: u8 = 1;
const OLD: &str = "o about aberto não respondeu; se ele foi atualizado, feche e abra de novo";

pub enum Entry {
    First(Door),
    Passed,
    Alone,
}

pub enum Visit {
    Open(Option<PathBuf>),
    Post(Post, Reply),
}

pub struct Door {
    lock: File,
    bell: UnixListener,
}

pub struct Line(BufReader<UnixStream>);

impl Door {
    pub fn answer(self, open: impl Fn(Visit) + Send + 'static) {
        thread::spawn(move || {
            let Self { lock: _lock, bell } = self;
            for guest in bell.incoming().flatten() {
                if let Ok(visit) = hear(guest) {
                    open(visit);
                }
            }
        });
    }
}

impl Iterator for Line {
    type Item = Echo;

    fn next(&mut self) -> Option<Echo> {
        let mut line = String::new();
        self.0.read_line(&mut line).ok()?;
        self.0.get_ref().set_read_timeout(None).ok()?;
        let record: EchoRecord = serde_json::from_str(&line).ok()?;
        Some(record.into())
    }
}

pub fn knock(root: &Path, folder: Option<&Path>) -> Entry {
    let bell = root.join("socket");
    let Ok(lock) = latch(root) else {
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

pub fn post(root: &Path, post: &Post, wake: impl FnOnce() -> io::Result<()>) -> io::Result<Line> {
    let bell = root.join("socket");
    let start = Instant::now();
    let mut wake = Some(wake);
    loop {
        match UnixStream::connect(&bell) {
            Ok(host) => return dictate(host, post),
            Err(_) if start.elapsed() < STARTUP => {}
            Err(_) => return Err(io::Error::new(ErrorKind::TimedOut, OLD)),
        }
        if let Some(wake) = wake.take_if(|_| free(root)) {
            wake()?;
        }
        thread::sleep(PAUSE);
    }
}

fn latch(root: &Path) -> io::Result<File> {
    let path = root.join("lock");
    file::parent(&path)?;
    let mut options = OpenOptions::new();
    options.create(true).truncate(false).write(true).open(&path)
}

fn free(root: &Path) -> bool {
    latch(root).is_ok_and(|lock| lock.try_lock().is_ok())
}

fn ring(bell: &Path, folder: Option<&Path>) -> io::Result<()> {
    let mut host = UnixStream::connect(bell)?;
    host.set_read_timeout(Some(PATIENCE))?;
    let folder = folder.map_or(&[][..], |folder| folder.as_os_str().as_bytes());
    host.write_all(folder)?;
    host.shutdown(Shutdown::Write)?;
    host.read_exact(&mut [0])
}

fn dictate(mut host: UnixStream, post: &Post) -> io::Result<Line> {
    host.set_read_timeout(Some(GREETING))?;
    host.read_exact(&mut [0])
        .map_err(|error| io::Error::new(error.kind(), OLD))?;
    host.write_all(&serde_json::to_vec(&PostRecord::from(post))?)?;
    host.shutdown(Shutdown::Write)?;
    host.set_read_timeout(Some(STARTUP))?;
    Ok(Line(BufReader::new(host)))
}

fn hear(mut guest: UnixStream) -> io::Result<Visit> {
    guest.set_read_timeout(Some(PATIENCE))?;
    guest.set_write_timeout(Some(PATIENCE))?;
    guest.write_all(&[HEARD])?;
    let mut said = Vec::new();
    guest.read_to_end(&mut said)?;
    if said.starts_with(b"{") {
        let record: PostRecord = serde_json::from_slice(&said)?;
        return Ok(Visit::Post(record.into(), reply(guest)));
    }
    let folder = PathBuf::from(OsString::from_vec(said));
    Ok(Visit::Open(
        Some(folder).filter(|folder| !folder.as_os_str().is_empty()),
    ))
}

fn reply(guest: UnixStream) -> Reply {
    Box::new(move |echo| {
        if let Ok(line) = serde_json::to_string(&EchoRecord::from(echo)) {
            (&guest).write_all(format!("{line}\n").as_bytes()).ok();
        }
    })
}
