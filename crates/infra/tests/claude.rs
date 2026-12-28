use std::env::temp_dir;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use about_core::agent::{Agent, Brief, Effort, Event, Mode, Start, Talk, Tool, Tuning};
use about_infra::claude::{Claude, ID};
use uuid::Uuid;

fn next(events: &Receiver<Event>, wanted: fn(&Event) -> bool) -> (Event, String) {
    let mut text = String::new();
    let mut seen = Vec::new();
    loop {
        let event = events
            .recv_timeout(Duration::from_secs(40))
            .unwrap_or_else(|_| panic!("the agent went quiet after {seen:?}: {text}"));
        if let Event::Text(part) = &event {
            text.push_str(part);
        } else {
            seen.push(event.clone());
        }
        if wanted(&event) {
            return (event, text);
        }
    }
}

#[test]
#[ignore = "talks to the installed Claude Code"]
fn a_real_conversation_streams_asks_and_stops() {
    let folder = temp_dir().join(format!("about-{}", Uuid::now_v7()));
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("nota.txt"), "o número é 42").unwrap();
    let brief = Brief {
        session: Uuid::now_v7().to_string(),
        start: Start::New,
        folder: folder.clone(),
        reach: Vec::new(),
        guarded: true,
        tuning: Tuning {
            agent: ID.into(),
            model: "haiku".into(),
            effort: None,
            mode: Mode::Ask,
        },
        manner: String::new(),
        inherit: false,
    };
    let (sender, events) = channel();
    let sink = Box::new(move |event| {
        sender.send(event).ok();
    });
    let mut talk = Claude.open(&brief, sink).unwrap();

    talk.send("Leia nota.txt e diga só o número.").unwrap();
    let (Event::Ask(ask), _) = next(&events, |event| matches!(event, Event::Ask(_))) else {
        unreachable!()
    };
    talk.answer(&ask.id, true).unwrap();
    let (_, text) = next(&events, |event| *event == Event::Done);
    assert!(text.contains("42"), "{text}");

    talk.send("Escreva um texto de mil palavras sobre café.")
        .unwrap();
    next(&events, |event| matches!(event, Event::Text(_)));
    talk.stop().unwrap();
    next(&events, |event| *event == Event::Stopped);

    drop(talk);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
#[ignore = "talks to the installed Claude Code"]
fn a_conversation_claude_forgot_is_reported_as_lost() {
    let brief = Brief {
        session: Uuid::now_v7().to_string(),
        start: Start::Resume,
        folder: temp_dir(),
        reach: Vec::new(),
        guarded: false,
        tuning: Tuning {
            agent: ID.into(),
            model: "haiku".into(),
            effort: None,
            mode: Mode::Ask,
        },
        manner: String::new(),
        inherit: false,
    };
    let (sender, events) = channel();
    let sink = Box::new(move |event| {
        sender.send(event).ok();
    });
    let mut talk = Claude.open(&brief, sink).unwrap();
    talk.send("oi").unwrap();
    next(&events, |event| *event == Event::Lost);
}

#[test]
#[ignore = "talks to the installed Claude Code"]
fn a_reopened_conversation_remembers() {
    let mut brief = Brief {
        session: Uuid::now_v7().to_string(),
        start: Start::New,
        folder: temp_dir(),
        reach: Vec::new(),
        guarded: false,
        tuning: Tuning {
            agent: ID.into(),
            model: "haiku".into(),
            effort: None,
            mode: Mode::Ask,
        },
        manner: "Termine toda resposta com a palavra FIM.".into(),
        inherit: false,
    };
    let ask = |brief: &Brief, text: &str| {
        let (sender, events) = channel();
        let sink = Box::new(move |event| {
            sender.send(event).ok();
        });
        let mut talk = Claude.open(brief, sink).unwrap();
        talk.send(text).unwrap();
        next(&events, |event| *event == Event::Done).1
    };
    ask(&brief, "A palavra combinada é abacate. Diga ok.");
    brief.start = Start::Resume;
    brief.tuning = Tuning {
        agent: ID.into(),
        model: "sonnet".into(),
        effort: Some(Effort::Low),
        mode: Mode::Plan,
    };
    let reply = ask(&brief, "Qual a palavra combinada?");
    assert!(reply.to_lowercase().contains("abacate"), "{reply}");
    assert!(reply.contains("FIM"), "{reply}");
}

#[test]
#[ignore = "talks to the installed Claude Code"]
fn the_agent_asks_about_the_other_sessions() {
    let brief = Brief {
        session: Uuid::now_v7().to_string(),
        start: Start::New,
        folder: temp_dir(),
        reach: Vec::new(),
        guarded: false,
        tuning: Tuning {
            agent: ID.into(),
            model: "haiku".into(),
            effort: None,
            mode: Mode::Ask,
        },
        manner: String::new(),
        inherit: false,
    };
    let (sender, events) = channel();
    let sink = Box::new(move |event| {
        sender.send(event).ok();
    });
    let mut talk = Claude.open(&brief, sink).unwrap();
    talk.send("Que outras conversas existem? Consulte tudo que puder, inclusive ListAgents, e diga os títulos.")
        .unwrap();
    let (Event::Call(call), _) = next(&events, |event| matches!(event, Event::Call(_))) else {
        unreachable!()
    };
    talk.tell(&call.id, "- Reembolso (trabalhando): o frete volta?")
        .unwrap();
    let (_, text) = next(&events, |event| *event == Event::Done);
    assert!(text.contains("Reembolso"), "{text}");
    let titles = text.matches("- ").count() + text.matches("• ").count();
    assert!(titles <= 1, "{text}");
}

#[test]
#[ignore = "talks to the installed Claude Code"]
fn the_agent_writes_a_context() {
    let brief = Brief {
        session: Uuid::now_v7().to_string(),
        start: Start::New,
        folder: temp_dir(),
        reach: Vec::new(),
        guarded: false,
        tuning: Tuning {
            agent: ID.into(),
            model: "haiku".into(),
            effort: None,
            mode: Mode::Ask,
        },
        manner: String::new(),
        inherit: false,
    };
    let (sender, events) = channel();
    let sink = Box::new(move |event| {
        sender.send(event).ok();
    });
    let mut talk = Claude.open(&brief, sink).unwrap();
    talk.send("Salve no contexto Pagamento: a loja aceita Pix e cartão em 3 vezes.")
        .unwrap();
    let (Event::Call(call), _) = next(&events, |event| matches!(event, Event::Call(_))) else {
        unreachable!()
    };
    let Tool::Propose { name, text } = call.tool else {
        panic!("{call:?}");
    };
    assert_eq!(name, "Pagamento");
    assert!(text.contains("Pix"), "{text}");
    talk.tell(
        &call.id,
        "Proposta registrada. Espera a aprovação do usuário.",
    )
    .unwrap();
    next(&events, |event| *event == Event::Done);
}

fn haiku() -> Brief {
    Brief {
        session: Uuid::now_v7().to_string(),
        start: Start::New,
        folder: temp_dir(),
        reach: Vec::new(),
        guarded: false,
        tuning: Tuning {
            agent: ID.into(),
            model: "haiku".into(),
            effort: None,
            mode: Mode::Ask,
        },
        manner: String::new(),
        inherit: false,
    }
}

fn open(brief: &Brief) -> (Box<dyn Talk>, Receiver<Event>) {
    let (sender, events) = channel();
    let sink = Box::new(move |event| {
        sender.send(event).ok();
    });
    (Claude.open(brief, sink).unwrap(), events)
}

#[test]
#[ignore = "talks to the installed Claude Code"]
fn a_branch_remembers_and_leaves_the_original_alone() {
    let main = haiku();
    let (mut talk, events) = open(&main);
    talk.send("A palavra combinada é abacate. Diga ok.")
        .unwrap();
    next(&events, |event| *event == Event::Done);
    talk.send("Escreva 300 palavras sobre café.").unwrap();
    next(&events, |event| matches!(event, Event::Text(_)));
    let (mut branch, heard) = open(&Brief {
        session: Uuid::now_v7().to_string(),
        start: Start::Fork {
            from: main.session.clone(),
            mark: None,
        },
        ..main.clone()
    });
    branch
        .send("A nova palavra é limão. Qual era a antiga?")
        .unwrap();
    let (_, text) = next(&heard, |event| *event == Event::Done);
    assert!(text.to_lowercase().contains("abacate"), "{text}");
    next(&events, |event| *event == Event::Done);
    talk.send("Qual é a palavra combinada? Responda só ela.")
        .unwrap();
    let (_, text) = next(&events, |event| *event == Event::Done);
    assert!(text.to_lowercase().contains("abacate"), "{text}");
}

#[test]
#[ignore = "talks to the installed Claude Code"]
fn a_fork_forgets_what_came_after_its_answer() {
    let main = haiku();
    let (mut talk, events) = open(&main);
    let mut marks = Vec::new();
    for fruit in ["manga", "kiwi"] {
        let text = format!("A fruta agora é {fruit}. Responda só ok.");
        talk.send(&text).unwrap();
        let (event, _) = next(&events, |event| matches!(event, Event::Mark(_)));
        let Event::Mark(mark) = event else { return };
        marks.push(mark);
        next(&events, |event| *event == Event::Done);
    }
    let fork = |from: &Brief, mark: &str| Brief {
        session: Uuid::now_v7().to_string(),
        start: Start::Fork {
            from: from.session.clone(),
            mark: Some(mark.to_owned()),
        },
        ..main.clone()
    };
    let ask = "Qual é a fruta agora? Responda só ela.";
    for (mark, fruit) in marks.iter().zip(["manga", "kiwi"]) {
        let (mut talk, events) = open(&fork(&main, mark));
        talk.send(ask).unwrap();
        let (_, text) = next(&events, |event| *event == Event::Done);
        assert!(text.to_lowercase().contains(fruit), "{text}");
    }
    let (mut talk, events) = open(&fork(&main, &Uuid::now_v7().to_string()));
    talk.send(ask).unwrap();
    next(&events, |event| *event == Event::Lost);
}
