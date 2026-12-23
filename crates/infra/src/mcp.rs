use std::io::{self, BufRead, Write};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use serde_json::{Value, json};

use crate::rpc;

const NEWEST: &str = "2025-06-18";
const VERSIONS: [&str; 3] = [NEWEST, "2025-03-26", "2024-11-05"];
const GARBLED: i32 = -32700;
const INVALID: i32 = -32602;

pub type Said = Result<String, String>;

pub enum Answer {
    Now(Said),
    Later(Box<dyn FnOnce() -> Said + Send>),
    Unknown,
}

pub trait Host {
    fn guide(&self) -> &str;
    fn tools(&self) -> Value;
    fn call(&self, guest: Option<&str>, tool: &str, given: &Value) -> Answer;
}

struct Pen<W>(Arc<Mutex<W>>);

impl<W> Clone for Pen<W> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<W: Write> Pen<W> {
    fn write(&self, message: &Value) -> io::Result<()> {
        let mut output = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        writeln!(output, "{message}")?;
        output.flush()
    }
}

pub fn serve<W>(host: &impl Host, input: impl BufRead, output: W) -> io::Result<()>
where
    W: Write + Send + 'static,
{
    let pen = Pen(Arc::new(Mutex::new(output)));
    let mut guest = None;
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            pen.write(&rpc::error(&Value::Null, GARBLED, "Parse error"))?;
            continue;
        };
        let (id, params) = (&message["id"], &message["params"]);
        let Some(method) = message["method"].as_str().filter(|_| !id.is_null()) else {
            continue;
        };
        let reply = match method {
            "initialize" => {
                guest = params["clientInfo"]["name"].as_str().map(str::to_owned);
                let version = params["protocolVersion"].as_str().unwrap_or_default();
                let known = VERSIONS.into_iter().find(|known| *known == version);
                let version = known.unwrap_or(NEWEST).into();
                rpc::result(id, greeting(&version, host.guide()))
            }
            "ping" => rpc::result(id, json!({})),
            "tools/list" => rpc::result(id, json!({ "tools": host.tools() })),
            "tools/call" => {
                let tool = params["name"].as_str().unwrap_or_default();
                match host.call(guest.as_deref(), tool, &params["arguments"]) {
                    Answer::Now(said) => rpc::result(id, told(said)),
                    Answer::Later(wait) => {
                        let (pen, id) = (pen.clone(), id.clone());
                        thread::spawn(move || pen.write(&rpc::result(&id, told(wait()))));
                        continue;
                    }
                    Answer::Unknown => rpc::error(id, INVALID, &format!("Unknown tool: {tool}")),
                }
            }
            _ => rpc::unknown(id),
        };
        pen.write(&reply)?;
    }
    Ok(())
}

pub fn greeting(version: &Value, guide: &str) -> Value {
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": "about", "version": env!("CARGO_PKG_VERSION") },
        "instructions": guide,
    })
}

pub fn said(text: &str) -> Value {
    json!({ "content": [{ "type": "text", "text": text }] })
}

fn told(answer: Said) -> Value {
    match answer {
        Ok(text) => said(&text),
        Err(why) => {
            let mut failed = said(&why);
            failed["isError"] = true.into();
            failed
        }
    }
}
