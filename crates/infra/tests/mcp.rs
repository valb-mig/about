use std::io::{self, Write};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use about_infra::mcp::{Answer, Host, serve};
use serde_json::{Value, json};

struct Fake;

impl Host for Fake {
    fn guide(&self) -> &str {
        "guia"
    }

    fn tools(&self) -> Value {
        json!([{ "name": "eco" }])
    }

    fn call(&self, guest: Option<&str>, tool: &str, given: &Value) -> Answer {
        let text = format!("{}: {}", guest.unwrap_or("?"), given["text"]);
        match tool {
            "eco" => Answer::Now(Ok(text)),
            "erro" => Answer::Now(Err("não deu".to_owned())),
            "depois" => Answer::Later(Box::new(|| Ok("chegou".to_owned()))),
            _ => Answer::Unknown,
        }
    }
}

struct Wire(Sender<Value>);

impl Write for Wire {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        Ok(bytes.len())
    }

    fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        for line in bytes
            .split(|byte| *byte == b'\n')
            .filter(|line| !line.is_empty())
        {
            self.0.send(serde_json::from_slice(line)?).ok();
        }
        Ok(())
    }

    fn write_fmt(&mut self, line: std::fmt::Arguments<'_>) -> io::Result<()> {
        self.write_all(line.to_string().as_bytes())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn play(lines: &[&str]) -> Receiver<Value> {
    let (sender, replies) = channel();
    serve(&Fake, lines.join("\n").as_bytes(), Wire(sender)).unwrap();
    replies
}

fn next(replies: &Receiver<Value>) -> Value {
    replies.recv_timeout(Duration::from_secs(5)).unwrap()
}

#[test]
fn a_guest_is_greeted_and_known_by_name() {
    let replies = play(&[
        r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-03-26","clientInfo":{"name":"mesa"}}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","id":"a","method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"eco","arguments":{"text":"oi"}}}"#,
    ]);
    let hello = next(&replies);
    assert_eq!(hello["result"]["protocolVersion"], "2025-03-26");
    assert_eq!(hello["result"]["instructions"], "guia");
    let tools = next(&replies);
    assert_eq!(tools["id"], "a");
    assert_eq!(tools["result"]["tools"][0]["name"], "eco");
    let text = &next(&replies)["result"]["content"][0]["text"];
    assert_eq!(text, "mesa: \"oi\"");
}

#[test]
fn a_version_we_do_not_speak_gets_ours() {
    let replies = play(&[
        r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2999-01-01"}}"#,
    ]);
    assert_eq!(next(&replies)["result"]["protocolVersion"], "2025-06-18");
}

#[test]
fn what_goes_wrong_is_told_and_the_line_goes_on() {
    let replies = play(&[
        "{quebrado",
        r#"{"jsonrpc":"2.0","id":1,"method":"resources/list"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"nada"}}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"erro"}}"#,
        r#"{"jsonrpc":"2.0","id":4,"method":"ping"}"#,
    ]);
    let codes = [-32700, -32601, -32602];
    assert_eq!(
        codes.map(|_| next(&replies)["error"]["code"].clone()),
        codes
    );
    let failed = next(&replies);
    assert_eq!(failed["result"]["isError"], true);
    assert_eq!(failed["result"]["content"][0]["text"], "não deu");
    assert_eq!(next(&replies)["result"], json!({}));
}

#[test]
fn a_long_wait_does_not_hold_the_others() {
    let replies = play(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"depois"}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#,
    ]);
    let mut both = [next(&replies), next(&replies)];
    both.sort_by_key(|reply| reply["id"].as_u64());
    assert_eq!(both[0]["result"]["content"][0]["text"], "chegou");
    assert_eq!(both[1]["id"], 2);
}
