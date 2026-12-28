use about_core::agent::{End, Event, Kind, News, Step};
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
    let full = r#"{"type":"result","subtype":"success","is_error":true,"result":"Prompt is too long","terminal_reason":"blocking_limit"}"#;
    assert_eq!(
        read(&[done, stopped, failed, full]),
        [
            Event::Done,
            Event::Stopped,
            Event::Failed("sem login".into()),
            Event::Full
        ]
    );
}

#[test]
fn the_context_is_measured_by_the_model_that_answers() {
    let start = r#"{"type":"stream_event","parent_tool_use_id":null,"event":{"type":"message_start","message":{"model":"claude-haiku-5-5"}}}"#;
    let delta = r#"{"type":"stream_event","parent_tool_use_id":null,"event":{"type":"message_delta","usage":{"input_tokens":2,"cache_creation_input_tokens":10,"cache_read_input_tokens":100,"output_tokens":8}}}"#;
    let done = r#"{"type":"result","is_error":false,"result":"ok","modelUsage":{"claude-haiku-5-5":{"contextWindow":200},"claude-opus-5-6":{"contextWindow":1000}}}"#;
    let inner = delta.replace("null", r#""toolu_1""#);
    assert_eq!(
        read(&[start, delta, &inner, done]),
        [Event::Used(120), Event::Room(200), Event::Done]
    );
}

#[test]
fn an_answer_is_marked_with_the_place_it_has_in_the_conversation() {
    let said = r#"{"type":"assistant","uuid":"u1","parent_tool_use_id":null,"message":{"model":"m","content":[{"type":"text","text":"ok"}]}}"#;
    let inner = said.replace("null", r#""toolu_1""#);
    let own = said.replace(r#""m""#, r#""<synthetic>""#);
    let used = said.replace(r#"{"type":"text","text":"ok"}"#, r#"{"type":"thinking"}"#);
    let gone = r#"{"type":"result","is_error":true,"errors":["No message found with message.uuid of: u1"]}"#;
    assert_eq!(
        read(&[said, &inner, &own, &used, gone]),
        [Event::Mark("u1".into()), Event::Lost]
    );
}

#[test]
fn unknown_lines_are_ignored() {
    assert!(
        read(&[
            "not json",
            r#"{"type":"rate_limit_event"}"#,
            r#"{"type":"system","subtype":"status"}"#
        ])
        .is_empty()
    );
}

#[test]
fn a_background_agent_has_its_own_news() {
    let mut reader = Reader::default();
    let started = r#"{"type":"system","subtype":"task_started","task_id":"t1","tool_use_id":"toolu_1","description":"Comparar bancos","is_backgrounded":true,"task_type":"local_agent"}"#;
    let step = r#"{"type":"assistant","parent_tool_use_id":"toolu_1","message":{"content":[{"type":"tool_use","id":"x","name":"Read","input":{"file_path":"/tmp/taxas.md"}}]}}"#;
    let ask = r#"{"type":"control_request","request_id":"r1","request":{"subtype":"can_use_tool","tool_name":"Bash","agent_id":"t1","input":{"command":"ls"}}}"#;
    let result =
        r#"{"type":"result","is_error":false,"result":"ok","terminal_reason":"completed"}"#;
    let ended = r#"{"type":"system","subtype":"task_notification","task_id":"t1","status":"completed","summary":"B"}"#;
    let news = |news| [Event::Errand("t1".into(), news)];
    assert_eq!(
        reader.read(started),
        news(News::Began(Kind::Agent, "Comparar bancos".into()))
    );
    assert_eq!(
        reader.read(step),
        news(News::Step(Step::Read("taxas.md".into())))
    );
    assert!(matches!(
        &reader.read(ask)[..],
        [Event::Errand(_, News::Ask(_))]
    ));
    assert_eq!(reader.read(result), [Event::Done]);
    assert!(reader.take("r1").is_some());
    assert_eq!(reader.read(ended), news(News::Ended(End::Done("B".into()))));
    assert_eq!(
        reader.read(r#"{"type":"system","subtype":"init"}"#),
        [Event::Woke]
    );
}

#[test]
fn a_background_command_has_its_own_news() {
    let mut reader = Reader::default();
    let started = r#"{"type":"system","subtype":"task_started","task_id":"b1","tool_use_id":"toolu_1","description":"Espera curta","is_backgrounded":true,"task_type":"local_bash"}"#;
    let front = started.replace("true", "false").replace("b1", "b2");
    let ended = r#"{"type":"system","subtype":"task_notification","task_id":"b1","tool_use_id":"toolu_1","status":"completed","summary":"Background command completed"}"#;
    let began = News::Began(Kind::Process, "Espera curta".into());
    assert!(reader.read(&front).is_empty());
    assert_eq!(reader.read(started), [Event::Errand("b1".into(), began)]);
    assert!(matches!(
        &reader.read(ended)[..],
        [Event::Errand(_, News::Ended(End::Done(_)))]
    ));
}

#[test]
fn tools_say_what_they_touched() {
    let used = |name: &str, input: &str| {
        let line = format!(
            r#"{{"type":"assistant","parent_tool_use_id":null,"message":{{"content":[{{"type":"tool_use","id":"t","name":"{name}","input":{input}}}]}}}}"#
        );
        match &read(&[&line])[..] {
            [Event::Step(step)] => step.clone(),
            other => panic!("{other:?}"),
        }
    };
    let url = r#"{"url":"https://www.gpui.rs/docs?x=1"}"#;
    assert_eq!(used("WebFetch", url), Step::Web("gpui.rs".into()));
    let mocha = Step::Connector {
        server: "mocha".into(),
        tool: "ver_tela".into(),
    };
    assert_eq!(used("mcp__mocha__ver_tela", "{}"), mocha);
    assert!(!used("ToolSearch", "{}").tool());
}
