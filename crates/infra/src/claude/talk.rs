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
    input: Arc<Mutex<ChildStdin>>,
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
        let input = Arc::new(Mutex::new(input));
        let shared = reader.clone();
        let back = input.clone();
        thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                let (events, replies) = {
                    let mut reader = lock(&shared);
                    (reader.read(&line), reader.replies())
                };
                for reply in replies {
                    put(&back, &reply).ok();
                }
                events.into_iter().for_each(&sink);
            }
            let text = complaint.join().unwrap_or_default();
            sink(match text.trim() {
                "" => Event::Closed,
                text => Event::Failed(text.to_owned()),
            });
            sink(Event::Closed);
        });
        let pipe = Self {
            child,
            input,
            reader,
        };
        put(&pipe.input, &wire::start())?;
        Ok(pipe)
    }
}

impl Talk for Pipe {
    fn send(&mut self, text: &str) -> Result<(), Fault> {
        put(&self.input, &wire::text(text))
    }

    fn stop(&mut self) -> Result<(), Fault> {
        put(&self.input, &wire::request("stop", "interrupt"))
    }

    fn end(&mut self, errand: &str) -> Result<(), Fault> {
        put(&self.input, &wire::end(errand))
    }

    fn tell(&mut self, call: &str, text: &str) -> Result<(), Fault> {
        let reply = lock(&self.reader).tell(call, text);
        reply.map_or(Ok(()), |reply| put(&self.input, &reply))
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
        put(&self.input, &reply)
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        self.child.kill().ok();
        self.child.wait().ok();
    }
}

fn put(input: &Mutex<ChildStdin>, message: &Value) -> Result<(), Fault> {
    let mut input = lock(input);
    writeln!(input, "{message}")
        .and_then(|()| input.flush())
        .map_err(broken)
}

fn lock<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

fn broken(error: std::io::Error) -> Fault {
    Fault::Broken(error.to_string())
}
