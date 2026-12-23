use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use about_core::agent::{Event, Fault, Sink};
use serde_json::Value;

const PAUSE: Duration = Duration::from_millis(500);

pub trait Script: Send + 'static {
    fn read(&mut self, line: &str) -> Vec<Event>;
    fn replies(&mut self) -> Vec<Value>;
    fn complain(&mut self, line: &str) -> Vec<Event>;
    fn farewell(&mut self) -> Option<String>;

    fn hesitates(&self) -> bool {
        false
    }

    fn settle(&mut self) -> Vec<Event> {
        Vec::new()
    }
}

pub struct Pipe<S: Script> {
    child: Child,
    line: Line<S>,
}

pub struct Line<S> {
    input: Arc<Mutex<ChildStdin>>,
    script: Arc<Mutex<S>>,
    sink: Arc<Mutex<Sink>>,
}

impl<S> Clone for Line<S> {
    fn clone(&self) -> Self {
        Self {
            input: self.input.clone(),
            script: self.script.clone(),
            sink: self.sink.clone(),
        }
    }
}

impl<S: Script> Line<S> {
    pub fn play(&self, act: impl FnOnce(&mut S) -> Vec<Event>) -> Result<(), Fault> {
        let (replies, hesitates) = {
            let sink = lock(&self.sink);
            let mut script = lock(&self.script);
            act(&mut script).into_iter().for_each(&*sink);
            (script.replies(), script.hesitates())
        };
        let sent = replies.iter().try_for_each(|reply| put(&self.input, reply));
        if hesitates {
            let line = self.clone();
            thread::spawn(move || {
                thread::sleep(PAUSE);
                line.play(S::settle).ok();
            });
        }
        sent
    }
}

impl<S: Script> Pipe<S> {
    pub fn open(
        mut command: Command,
        name: &'static str,
        script: S,
        sink: Sink,
    ) -> Result<Self, Fault> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| match error.kind() {
                ErrorKind::NotFound => Fault::Missing(name),
                _ => broken(error),
            })?;
        let (Some(input), Some(output), Some(errors)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            return Err(Fault::Broken("sem entrada ou saída".to_owned()));
        };
        let line = Line {
            input: Arc::new(Mutex::new(input)),
            script: Arc::new(Mutex::new(script)),
            sink: Arc::new(Mutex::new(sink)),
        };
        let aside = line.clone();
        let complaints = thread::spawn(move || {
            for said in BufReader::new(errors).lines().map_while(Result::ok) {
                aside.play(|script| script.complain(&said)).ok();
            }
        });
        let main = line.clone();
        thread::spawn(move || {
            for said in BufReader::new(output).lines().map_while(Result::ok) {
                main.play(|script| script.read(&said)).ok();
            }
            complaints.join().ok();
            let ending = |script: &mut S| {
                let why = script.farewell();
                let failed = why.map(Event::Failed).into_iter();
                failed.chain([Event::Closed]).collect()
            };
            main.play(ending).ok();
        });
        let pipe = Self { child, line };
        pipe.play(|_| Vec::new())?;
        Ok(pipe)
    }

    pub fn play(&self, act: impl FnOnce(&mut S) -> Vec<Event>) -> Result<(), Fault> {
        self.line.play(act)
    }

    pub fn line(&self) -> Line<S> {
        self.line.clone()
    }

    pub fn put(&self, message: &Value) -> Result<(), Fault> {
        put(&self.line.input, message)
    }

    pub fn script(&self) -> MutexGuard<'_, S> {
        lock(&self.line.script)
    }
}

impl<S: Script> Drop for Pipe<S> {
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
