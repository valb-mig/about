use about_core::agent::{Ask, Event, Start, Step};
use serde_json::{Value, json};

use super::{Opening, Reader};
use crate::pipe::Script as _;

const READY: &str = r#"{"jsonrpc":"2.0","id":2,"result":{"sessionId":"ses_1","models":{"currentModelId":"a/um","availableModels":[{"modelId":"a/um"},{"modelId":"a/um/high"},{"modelId":"a/dois"}]},"modes":{"currentModeId":"build","availableModes":[{"id":"build"},{"id":"plan"}]}}}"#;
const ABLE: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":1,"agentCapabilities":{"loadSession":true,"sessionCapabilities":{"fork":{},"resume":{}}}}}"#;

fn opening(start: Start) -> Opening {
    Opening {
        name: "Fake",
        folder: "/mesa".into(),
        session: "ses_0".into(),
        start,
        model: None,
        variant: None,
        mode: "build",
        manner: String::new(),
        complaint: |line| line.strip_prefix("ERROR ").map(str::to_owned),
    }
}

fn update(update: Value) -> String {
    json!({ "method": "session/update", "params": { "sessionId": "ses_1", "update": update } })
        .to_string()
}

fn chunk(text: &str) -> String {
    let content = json!({ "type": "text", "text": text });
    update(json!({ "sessionUpdate": "agent_message_chunk", "content": content }))
}

fn tool(status: &str, input: Value) -> String {
    update(json!({
        "sessionUpdate": "tool_call_update", "toolCallId": "t1", "title": "read",
        "kind": "read", "status": status, "rawInput": input,
    }))
}

fn permission(id: u64) -> String {
    json!({ "id": id, "method": "session/request_permission", "params": {
        "toolCall": { "toolCallId": "t1", "title": "read", "kind": "read", "rawInput": {} },
        "options": [
            { "optionId": "once", "kind": "allow_once" },
            { "optionId": "always", "kind": "allow_always" },
            { "optionId": "reject", "kind": "reject_once" },
        ],
    } })
    .to_string()
}

fn ended(id: &Value, why: &str) -> String {
    json!({ "id": id, "result": { "stopReason": why } }).to_string()
}

fn talking() -> (Reader, Value) {
    let mut reader = Reader::new(opening(Start::Resume), Vec::new());
    reader.read(ABLE);
    reader.read(READY);
    reader.replies();
    reader.send("oi");
    let sent = reader.replies().remove(0);
    assert_eq!(sent["method"], "session/prompt");
    (reader, sent["id"].clone())
}

fn methods(reader: &mut Reader) -> Vec<String> {
    let sent = reader.replies().into_iter();
    sent.map(|sent| sent["method"].as_str().unwrap_or("reply").to_owned())
        .collect()
}

#[test]
fn the_text_waits_for_the_session_to_be_ready() {
    let mut reader = Reader::new(
        Opening {
            model: Some("a/um".into()),
            variant: Some("high"),
            mode: "plan",
            manner: "Seja breve.".into(),
            ..opening(Start::New)
        },
        Vec::new(),
    );
    reader.send("oi");
    assert_eq!(methods(&mut reader), ["initialize"]);
    reader.read(ABLE);
    assert_eq!(methods(&mut reader), ["session/new"]);
    assert_eq!(reader.read(READY), [Event::Named("ses_1".into())]);
    let tuned = reader.replies();
    assert_eq!(tuned[0]["params"]["modelId"], "a/um/high");
    assert_eq!(tuned[1]["params"]["modeId"], "plan");
    reader.read(r#"{"id":3,"result":{}}"#);
    assert!(reader.replies().is_empty());
    reader.read(r#"{"id":4,"result":{}}"#);
    let sent = reader.replies().remove(0);
    let text = sent["params"]["prompt"][0]["text"].as_str().unwrap();
    assert!(text.contains("Seja breve.") && text.ends_with("\n\noi"));
}

fn fork() -> Start {
    Start::Fork {
        from: "ses_9".into(),
        mark: None,
    }
}

#[test]
fn a_model_that_is_gone_is_said_and_a_conversation_that_is_gone_is_lost() {
    let mut reader = Reader::new(
        Opening {
            model: Some("a/sumiu".into()),
            ..opening(Start::Resume)
        },
        Vec::new(),
    );
    reader.read(ABLE);
    assert!(matches!(&reader.read(READY)[..], [Event::Failed(why)] if why.contains("a/sumiu")));

    let broken = r#"{"id":2,"error":{"code":-32603,"message":"Internal error","data":{}}}"#;
    for (start, method) in [(Start::Resume, "session/resume"), (fork(), "session/fork")] {
        let mut reader = Reader::new(opening(start), Vec::new());
        reader.read(ABLE);
        let sent = reader.replies().pop().unwrap();
        assert_eq!(sent["method"], method);
        assert_eq!(reader.read(broken), [Event::Lost]);
    }
    let mut reader = Reader::new(opening(fork()), Vec::new());
    let unable = r#"{"id":1,"result":{"agentCapabilities":{}}}"#;
    assert_eq!(reader.read(unable), [Event::Lost]);
}

#[test]
fn only_what_answers_the_message_is_shown() {
    let mut reader = Reader::new(opening(Start::Resume), Vec::new());
    reader.read(ABLE);
    assert!(reader.read(&chunk("história repetida")).is_empty());

    let (mut reader, prompt) = talking();
    assert_eq!(reader.read(&chunk("um")), [Event::Text("um".into())]);
    assert!(reader.read(&tool("pending", json!({}))).is_empty());
    let input = json!({ "filePath": "/mesa/nota.txt" });
    let step = Event::Step(Step::Read("nota.txt".into()));
    assert_eq!(reader.read(&tool("in_progress", input.clone())), [step]);
    assert!(reader.read(&tool("completed", input)).is_empty());
    let gap = Event::Text("\n\n".into());
    assert_eq!(
        reader.read(&chunk("dois")),
        [gap, Event::Text("dois".into())]
    );
    assert_eq!(reader.read(&ended(&prompt, "end_turn")), [Event::Done]);
    assert!(reader.read(&chunk("atrasado")).is_empty());
}

#[test]
fn a_permission_waits_to_know_what_it_is_about() {
    let (mut reader, _) = talking();
    assert!(reader.read(&permission(0)).is_empty());
    assert!(reader.hesitates());
    let input = json!({ "filePath": "/mesa/nota.txt" });
    let events = reader.read(&tool("in_progress", input));
    let ask = Ask {
        id: "0".into(),
        step: Step::Read("nota.txt".into()),
        detail: "/mesa/nota.txt".into(),
    };
    assert_eq!(events[1], Event::Ask(ask));
    reader.answer("0", true);
    let reply = reader.replies().remove(0);
    assert_eq!(reply["result"]["outcome"]["optionId"], "once");

    assert_eq!(reader.read(&permission(1)).len(), 1);
    reader.answer("1", false);
    let reply = reader.replies().remove(0);
    assert_eq!(reply["result"]["outcome"]["optionId"], "reject");

    let (mut reader, _) = talking();
    reader.read(&permission(0));
    assert!(matches!(&reader.settle()[..], [Event::Ask(_)]));
}

#[test]
fn stopping_wins_over_what_the_agent_says_it_was() {
    let (mut reader, prompt) = talking();
    reader.read(&chunk("um"));
    reader.read(&permission(0));
    assert!(reader.stop().is_empty());
    let sent = reader.replies();
    assert_eq!(sent[0]["method"], "session/cancel");
    assert_eq!(sent[1]["result"]["outcome"]["outcome"], "cancelled");
    assert!(reader.read(&chunk("resto")).is_empty());
    assert_eq!(reader.read(&ended(&prompt, "end_turn")), [Event::Stopped]);

    let mut reader = Reader::new(opening(Start::New), Vec::new());
    reader.send("oi");
    assert_eq!(reader.stop(), [Event::Stopped]);
}

#[test]
fn a_silent_end_tells_why() {
    let (mut reader, prompt) = talking();
    assert!(reader.read(&ended(&prompt, "end_turn")).is_empty());
    assert!(reader.hesitates());
    reader.complain("ERROR chave inválida");
    let why = Event::Failed("chave inválida".into());
    assert_eq!(reader.settle(), [why]);

    let (mut reader, prompt) = talking();
    reader.read(&ended(&prompt, "end_turn"));
    assert!(matches!(&reader.settle()[..], [Event::Failed(_)]));
}

#[test]
fn an_error_that_repeats_ends_the_wait() {
    let (mut reader, prompt) = talking();
    for _ in 0..2 {
        assert!(reader.complain("ERROR limite").is_empty());
    }
    let why = Event::Failed("limite".into());
    assert_eq!(reader.complain("ERROR limite"), [why]);
    assert_eq!(methods(&mut reader), ["session/cancel"]);
    assert!(reader.read(&ended(&prompt, "end_turn")).is_empty());
    reader.send("de novo");
    assert_eq!(methods(&mut reader), ["session/prompt"]);
}

#[test]
fn a_method_we_do_not_have_is_refused() {
    let (mut reader, _) = talking();
    reader.read(r#"{"id":7,"method":"fs/write_text_file","params":{}}"#);
    assert_eq!(reader.replies()[0]["error"]["code"], -32601);
}
