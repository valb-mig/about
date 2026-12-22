use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use about_core::agent::{Event, Fault, Sink, Talk};
use serde_json::Value;

use super::Reader;
use super::wire;

pub struct Pipe {
    child: Child,
    input: ChildStdin,
    reader: Arc<Mutex<Reader>>,
}

impl Pipe {
    pub fn open(mut command: Command, sink: Sink) -> Result<Self, Fault> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| match error.kind() {
                ErrorKind::NotFound => Fault::Missing("Claude Code"),
                _ => broken(error),
            })?;
        let (Some(input), Some(output), Some(mut errors)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            return Err(Fault::Broken("sem entrada ou saída".to_owned()));
        };
        let complaint = thread::spawn(move || {
            let mut text = String::new();
            errors.read_to_string(&mut text).ok();
            text
        });
        let reader = Arc::new(Mutex::new(Reader::default()));
        let shared = reader.clone();
        thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                let events = lock(&shared).read(&line);
                events.into_iter().for_each(&sink);
            }
            let text = complaint.join().unwrap_or_default();
            sink(match text.trim() {
                "" => Event::Closed,
                text => Event::Failed(text.to_owned()),
            });
            sink(Event::Closed);
        });
        let mut pipe = Self {
            child,
            input,
            reader,
        };
        pipe.put(&wire::request("start", "initialize"))?;
        Ok(pipe)
    }

    fn put(&mut self, message: &Value) -> Result<(), Fault> {
        writeln!(self.input, "{message}")
            .and_then(|()| self.input.flush())
            .map_err(broken)
    }
}

impl Talk for Pipe {
    fn send(&mut self, text: &str) -> Result<(), Fault> {
        self.put(&wire::text(text))
    }

    fn stop(&mut self) -> Result<(), Fault> {
        self.put(&wire::request("stop", "interrupt"))
    }

    fn answer(&mut self, ask: &str, allow: bool) -> Result<(), Fault> {
        let Some(input) = lock(&self.reader).take(ask) else {
            return Ok(());
        };
        let reply = if allow {
            wire::allow(ask, input)
        } else {
            wire::deny(ask)
        };
        self.put(&reply)
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        self.child.kill().ok();
        self.child.wait().ok();
    }
}

fn lock(reader: &Mutex<Reader>) -> MutexGuard<'_, Reader> {
    reader.lock().unwrap_or_else(PoisonError::into_inner)
}

fn broken(error: std::io::Error) -> Fault {
    Fault::Broken(error.to_string())
}
