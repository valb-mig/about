use std::env::temp_dir;
use std::fs;
use std::path::PathBuf;

use about_core::agent::Step;
use about_core::archive::Archive as _;
use about_core::session::Voice;
use about_infra::claude::Archive;
use uuid::Uuid;

struct Room(PathBuf);

impl Room {
    fn new() -> Self {
        Self(temp_dir().join(format!("about-archive-{}", Uuid::now_v7())))
    }

    fn keep(&self, id: &str, lines: &[&str]) -> Archive {
        let folder = self.0.join("-srv-cafe");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(format!("{id}.jsonl")), lines.join("\n")).unwrap();
        Archive::new(self.0.clone())
    }

    fn talk(&self, lines: &[&str]) -> Vec<(Voice, String)> {
        let turns = self.keep("um", lines).read("um").unwrap();
        turns
            .into_iter()
            .map(|turn| (turn.voice, turn.text))
            .collect()
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

fn user(text: &str) -> (Voice, String) {
    (Voice::User, text.into())
}

fn agent(text: &str) -> (Voice, String) {
    (Voice::Agent, text.into())
}

const MODE: &str = r#"{"type":"mode","mode":"normal","sessionId":"um"}"#;
const ASK: &str = r#"{"type":"user","uuid":"a","parentUuid":null,"cwd":"/srv/cafe","timestamp":"2026-12-24T10:00:05.123Z","origin":{"kind":"human"},"message":{"role":"user","content":"Qual grão?\nPara filtro."}}"#;
const TOOL: &str = r#"{"type":"assistant","uuid":"b","parentUuid":"a","timestamp":"2026-12-24T10:00:06Z","message":{"model":"m","content":[{"type":"thinking","thinking":"hm"},{"type":"text","text":"Vou ver."},{"type":"tool_use","id":"t","name":"Read","input":{"file_path":"/srv/cafe/graos.md"}}]}}"#;
const RESULT: &str = r#"{"type":"user","uuid":"c","parentUuid":"b","toolUseResult":{"file":"x"},"message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"t","content":"segredo"}]}}"#;
const REPLY: &str = r#"{"type":"assistant","uuid":"d","parentUuid":"c","timestamp":"2026-12-24T10:01:00Z","message":{"model":"m","content":[{"type":"text","text":"Catuaí."}]}}"#;
const GUESS: &str = r#"{"type":"ai-title","aiTitle":"Escolha do grão","sessionId":"um"}"#;
const CLEAR: &str = r#"{"type":"user","message":{"role":"user","content":"<command-name>/clear</command-name><command-args></command-args>"}}"#;
const NAME: &str = r#"{"type":"custom-title","customTitle":"Grãos","sessionId":"um"}"#;

#[test]
fn an_answer_keeps_its_place_in_the_conversation() {
    let room = Room::new();
    let turns = room.keep("um", &[ASK, TOOL, RESULT, REPLY]).read("um");
    let turns = turns.unwrap();
    assert_eq!(
        (&turns[0].mark, turns[1].mark.as_deref()),
        (&None, Some("d"))
    );
}

#[test]
fn a_conversation_is_listed_with_its_title_and_first_folder() {
    let room = Room::new();
    let other = ASK.replace("/srv/cafe", "/srv/outra");
    let past = room
        .keep("um", &[MODE, ASK, REPLY, GUESS, &other])
        .list()
        .remove(0);
    assert_eq!((&*past.link.agent, &*past.link.id), ("claude", "um"));
    assert_eq!(past.title, "Escolha do grão");
    assert_eq!(past.folder, Some("/srv/cafe".into()));
    assert!(past.at > 0);

    let named = room.keep("um", &[ASK, REPLY, NAME, GUESS]).list().remove(0);
    assert_eq!(named.title, "Grãos");
    let plain = room.keep("um", &[CLEAR, ASK, REPLY]).list().remove(0);
    assert_eq!(plain.title, "Qual grão?");
}

#[test]
fn what_nobody_answered_is_not_listed() {
    let room = Room::new();
    assert!(Archive::new(room.0.clone()).list().is_empty());
    assert!(
        room.keep("um", &[MODE, "estragada", CLEAR, GUESS])
            .list()
            .is_empty()
    );
    assert!(room.keep("um", &[]).read("outra").is_err());
}

#[test]
fn a_question_and_its_whole_answer_make_a_topic() {
    let room = Room::new();
    let turns = room
        .keep("um", &[MODE, ASK, TOOL, RESULT, REPLY])
        .read("um")
        .unwrap();
    let [asked, reply] = &turns[..] else {
        panic!("{turns:?}")
    };
    assert_eq!(asked.text, "Qual grão?\nPara filtro.");
    assert_eq!(reply.text, "Vou ver.\n\nCatuaí.");
    assert_eq!(reply.tools, [Step::Read("graos.md".into())]);
    assert_eq!(asked.topic, reply.topic);
    assert_eq!(
        (asked.agent.as_deref(), reply.agent.as_deref()),
        (None, Some("claude"))
    );
    assert_eq!((asked.at, reply.at), (1_798_106_405, 1_798_106_460));
}

#[test]
fn what_the_user_did_not_write_stays_out() {
    let room = Room::new();
    let told = |extra: &str, text: &str| {
        format!(r#"{{"type":"user",{extra}"message":{{"role":"user","content":"{text}"}}}}"#)
    };
    let lines = [
        told(
            "",
            "<command-name>/clear</command-name><command-args></command-args>",
        ),
        ASK.to_owned(),
        REPLY.replace(r#""m""#, r#""<synthetic>""#),
        REPLY.to_owned(),
        told(r#""isMeta":true,"#, "aviso"),
        told(r#""isCompactSummary":true,"#, "resumo"),
        told(r#""origin":{"kind":"task-notification"},"#, "tarefa"),
        told("", "[Request interrupted by user]"),
    ];
    let lines = lines.iter().map(String::as_str).collect::<Vec<_>>();
    let kept = [user("Qual grão?\nPara filtro."), agent("Catuaí.")];
    assert_eq!(room.talk(&lines), kept);
}

#[test]
fn a_command_with_an_answer_and_a_message_written_meanwhile_count() {
    let room = Room::new();
    let command = r#"{"type":"user","message":{"role":"user","content":"<command-name>/moer</command-name><command-message>moer</command-message><command-args>fino</command-args>"}}"#;
    let waited = r#"{"type":"attachment","attachment":{"type":"queued_command","commandMode":"prompt","prompt":"E a água?"}}"#;
    let blocks = r#"{"type":"user","message":{"role":"user","content":[{"type":"text","text":"<ide_opened_file>x</ide_opened_file>"},{"type":"image","source":{}}]}}"#;
    assert_eq!(
        room.talk(&[command, REPLY, waited, REPLY, blocks]),
        [
            user("/moer fino"),
            agent("Catuaí."),
            user("E a água?"),
            agent("Catuaí."),
            user("[imagem]"),
        ]
    );
}

#[test]
fn notices_from_the_app_are_not_part_of_the_question() {
    let room = Room::new();
    let notice = "[about] Arquivos:\\n- /srv/cafe\\n\\n[about] Aviso.\\n\\nQual grão?";
    let asked = ASK.replace("Qual grão?", notice);
    let only = ASK.replace("Qual grão?\\nPara filtro.", "[about] Só um aviso.");
    let lines = [&*asked, REPLY, &only];
    let past = room.keep("um", &lines).list().remove(0);
    assert_eq!(past.title, "Qual grão?");
    let kept = [user("Qual grão?\nPara filtro."), agent("Catuaí.")];
    assert_eq!(room.talk(&lines), kept);
}

#[test]
fn an_abandoned_path_is_left_behind() {
    let room = Room::new();
    let next = |id: &str, parent: &str, text: &str| {
        let line = ASK.replace("Qual grão?\\nPara filtro.", text);
        let line = line.replace(r#""uuid":"a""#, &format!(r#""uuid":"{id}""#));
        line.replace("null", &format!(r#""{parent}""#))
    };
    let answer = |id: &str, parent: &str, text: &str| {
        let line = REPLY.replace("Catuaí.", text);
        let line = line.replace(r#""uuid":"d""#, &format!(r#""uuid":"{id}""#));
        line.replace(r#""c""#, &format!(r#""{parent}""#))
    };
    let lines = [
        ASK.to_owned(),
        answer("d", "a", "Catuaí."),
        next("e", "d", "Chá?"),
        answer("f", "e", "Não."),
        next("g", "d", "Moagem?"),
        answer("h", "g", "Média."),
    ];
    let lines = lines.iter().map(String::as_str).collect::<Vec<_>>();
    let kept = [
        user("Qual grão?\nPara filtro."),
        agent("Catuaí."),
        user("Moagem?"),
        agent("Média."),
    ];
    assert_eq!(room.talk(&lines), kept);
}

#[test]
#[ignore = "reads the conversations of this machine"]
fn every_conversation_of_this_machine_can_be_read() {
    use about_core::agent::Agent as _;
    use std::time::Instant;

    let archive = about_infra::claude::Claude.archive().unwrap();
    let start = Instant::now();
    let pasts = archive.list();
    println!("{} listed in {:?}", pasts.len(), start.elapsed());
    for past in &pasts {
        let start = Instant::now();
        let turns = archive.read(&past.link.id).unwrap();
        let asked = turns.iter().filter(|turn| turn.voice == Voice::User);
        println!(
            "{} asked, {} turns, {:?}",
            asked.count(),
            turns.len(),
            start.elapsed()
        );
        assert!(!turns.is_empty() && turns.iter().all(|turn| turn.at > 0));
        assert!(past.folder.is_some() && !past.title.is_empty());
    }
}

#[test]
fn what_was_said_before_a_tool_is_apart_from_the_answer() {
    let room = Room::new();
    let turns = room.keep("um", &[ASK, TOOL, RESULT, REPLY]).read("um");
    let reply = turns.unwrap().remove(1);
    assert_eq!(reply.asides(), ["Vou ver."]);
    assert_eq!(reply.answer(), "Catuaí.");
}
