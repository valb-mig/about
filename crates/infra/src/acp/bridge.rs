use std::collections::HashMap;
use std::env;
use std::io::{self, BufRead as _, BufReader, Write as _};
use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use about_core::agent::{Call, Event};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Reader, wire};
use crate::disk::parent;
use crate::pipe::Line;
use crate::tools::{self, Served};

type Calls = Arc<Mutex<HashMap<String, (Value, UnixStream)>>>;

pub struct Bridge {
    path: PathBuf,
    calls: Calls,
    closed: Arc<AtomicBool>,
}

impl Bridge {
    pub fn build() -> io::Result<(Self, UnixListener)> {
        let room = env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
        let room = room.filter(|room| room.is_dir());
        let folder = room
            .unwrap_or_else(env::temp_dir)
            .join(format!("about-{}", Uuid::now_v7()));
        let path = folder.join("tools");
        parent(&path)?;
        let listener = UnixListener::bind(&path)?;
        let bridge = Self {
            path,
            calls: Calls::default(),
            closed: Arc::default(),
        };
        Ok((bridge, listener))
    }

    pub fn server(&self) -> Value {
        json!({
            "name": tools::NAME,
            "command": format!("/proc/{}/exe", process::id()),
            "args": ["--bridge", self.path],
            "env": [],
        })
    }

    pub fn listen(&self, listener: UnixListener, line: Line<Reader>) {
        let (calls, closed) = (self.calls.clone(), self.closed.clone());
        thread::spawn(move || {
            for guest in listener.incoming().flatten() {
                if closed.load(Ordering::Relaxed) {
                    break;
                }
                let (calls, line) = (calls.clone(), line.clone());
                thread::spawn(move || attend(guest, &calls, &line));
            }
        });
    }

    pub fn tell(&self, call: &str, text: &str) {
        let mut calls = self.calls.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((rpc, mut guest)) = calls.remove(call) {
            let reply = wire::result(&rpc, tools::said(text));
            writeln!(guest, "{reply}").ok();
        }
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::Relaxed);
        UnixStream::connect(&self.path).ok();
        std::fs::remove_file(&self.path).ok();
        if let Some(folder) = self.path.parent() {
            std::fs::remove_dir(folder).ok();
        }
    }
}

fn attend(guest: UnixStream, calls: &Calls, line: &Line<Reader>) -> Option<()> {
    let mut replies = guest.try_clone().ok()?;
    for said in BufReader::new(guest).lines().map_while(Result::ok) {
        let Ok(message) = serde_json::from_str::<Value>(&said) else {
            continue;
        };
        if message["id"].is_null() {
            continue;
        }
        match tools::serve(&message) {
            Served::Result(result) => {
                writeln!(replies, "{}", wire::result(&message["id"], result)).ok()?;
            }
            Served::Call(tool) => {
                let id = Uuid::now_v7().to_string();
                let waiting = (message["id"].clone(), replies.try_clone().ok()?);
                let mut calls = calls.lock().unwrap_or_else(PoisonError::into_inner);
                calls.insert(id.clone(), waiting);
                drop(calls);
                line.play(|_| vec![Event::Call(Call { id, tool })]).ok()?;
            }
        }
    }
    Some(())
}

pub fn bridge(path: &Path) -> io::Result<()> {
    let mut host = UnixStream::connect(path)?;
    let mut back = host.try_clone()?;
    thread::spawn(move || {
        io::copy(&mut io::stdin(), &mut host).ok();
        host.shutdown(Shutdown::Both).ok();
    });
    io::copy(&mut back, &mut io::stdout()).map(|_| ())
}
