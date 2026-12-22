use about_core::agent::{Event, Step};
use about_infra::claude::Reader;

fn read(lines: &[&str]) -> Vec<Event> {
    let mut reader = Reader::default();
    lines.iter().flat_map(|line| reader.read(line)).collect()
}

const START: &str = r#"{"type":"stream_event","parent_tool_use_id":null,"event":{"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}}"#;
const HELLO: &str = r#"{"type":"stream_event","parent_tool_use_id":null,"event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"olá"}}}"#;

#[test]
fn text_blocks_become_paragraphs() {
    assert_eq!(
        read(&[START, HELLO, START, HELLO]),
        [
            Event::Text("olá".into()),
            Event::Text("\n\n".into()),
            Event::Text("olá".into())
        ]
    );
}

#[test]
fn a_subagent_does_not_speak_in_the_session() {
    let line = HELLO.replace("null", r#""toolu_1""#);
    assert!(read(&[&line]).is_empty());
}

#[test]
fn a_tool_becomes_a_step_without_its_command() {
    let line = r#"{"type":"assistant","parent_tool_use_id":null,"message":{"content":[{"type":"thinking","thinking":""},{"type":"tool_use","id":"t","name":"Bash","input":{"command":"cargo test","description":"Roda os testes"}}]}}"#;
    assert_eq!(
        read(&[line]),
        [Event::Step(Step::Run("Roda os testes".into()))]
    );
}

#[test]
fn a_permission_keeps_the_input_for_the_answer() {
    let line = r#"{"type":"control_request","request_id":"r1","request":{"subtype":"can_use_tool","tool_name":"Read","input":{"file_path":"/tmp/nota.txt"}}}"#;
    let mut reader = Reader::default();
    let [Event::Ask(ask)] = &reader.read(line)[..] else {
        panic!("no ask");
    };
    assert_eq!(ask.step, Step::Read("nota.txt".into()));
    assert_eq!(ask.detail, "/tmp/nota.txt");
    assert_eq!(reader.take("r1").unwrap()["file_path"], "/tmp/nota.txt");
    assert!(reader.take("r1").is_none());
}

#[test]
fn results_tell_how_the_turn_ended() {
    let done = r#"{"type":"result","subtype":"success","is_error":false,"result":"ok","terminal_reason":"completed"}"#;
    let stopped = r#"{"type":"result","subtype":"error_during_execution","is_error":true,"terminal_reason":"aborted_streaming"}"#;
    let failed = r#"{"type":"result","subtype":"success","is_error":true,"result":"sem login"}"#;
    assert_eq!(
        read(&[done, stopped, failed]),
        [
            Event::Done,
            Event::Stopped,
            Event::Failed("sem login".into())
        ]
    );
}

#[test]
fn unknown_lines_are_ignored() {
    assert!(
        read(&[
            "not json",
            r#"{"type":"rate_limit_event"}"#,
            r#"{"type":"system","subtype":"init"}"#
        ])
        .is_empty()
    );
}
