use about_core::agent::{Ask, Event, Step};
use about_core::session::{Head, Session, State, Turn, Voice};

fn ask() -> Ask {
    Ask {
        id: "1".into(),
        step: Step::Read("nota.txt".into()),
        detail: "/tmp/nota.txt".into(),
    }
}

#[test]
fn reply_grows_below_what_was_written() {
    let mut session = Session::default();
    assert_eq!(session.write("  oi \n"), Some("oi".into()));
    session.apply(Event::Text("olá".into()));
    session.apply(Event::Text(", tudo bem?".into()));
    session.apply(Event::Done);
    let turns = session.turns();
    assert_eq!(turns.len(), 2);
    assert_eq!(
        (turns[0].voice, turns[0].text.as_str()),
        (Voice::User, "oi")
    );
    assert_eq!(turns[1].text, "olá, tudo bem?");
    assert!(session.idle());
}

#[test]
fn blank_text_is_not_sent() {
    let mut session = Session::default();
    assert_eq!(session.write(" \n "), None);
    assert!(session.turns().is_empty());
}

#[test]
fn text_written_during_work_goes_after_it() {
    let mut session = Session::default();
    session.write("um");
    assert_eq!(session.write("dois"), None);
    assert_eq!(session.queue().collect::<Vec<_>>(), ["dois"]);
    assert_eq!(session.apply(Event::Done), Some("dois".into()));
    assert_eq!(session.turns().len(), 2);
    assert_eq!(session.queue().count(), 0);
}

#[test]
fn stopping_holds_the_queue_until_resumed() {
    let mut session = Session::default();
    session.write("um");
    session.write("dois");
    assert_eq!(session.apply(Event::Stopped), None);
    assert!(session.idle());
    assert_eq!(session.resume(), Some("dois".into()));
}

#[test]
fn an_ask_waits_for_the_answer() {
    let mut session = Session::default();
    session.write("leia");
    session.apply(Event::Ask(ask()));
    assert_eq!(session.state(), &State::Waiting(ask()));
    session.answered();
    assert_eq!(session.state(), &State::Working(None));
}

#[test]
fn a_fault_shows_until_the_next_text() {
    let mut session = Session::default();
    session.write("um");
    session.apply(Event::Closed);
    assert!(session.fault().is_some());
    session.write("dois");
    assert_eq!(session.fault(), None);
}

#[test]
fn late_events_do_not_reopen_an_idle_session() {
    let mut session = Session::default();
    session.write("um");
    session.apply(Event::Stopped);
    session.apply(Event::Text("resto".into()));
    assert_eq!(session.turns().len(), 1);
    assert!(session.idle());
}

#[test]
fn a_reply_settles_only_when_it_ends() {
    let mut session = Session::default();
    session.write("um");
    assert_eq!(session.settled().len(), 1);
    session.apply(Event::Text("resposta".into()));
    assert_eq!(session.settled().len(), 1);
    session.write("dois");
    session.apply(Event::Done);
    assert_eq!(session.settled().len(), 3);
}

#[test]
fn a_head_takes_its_title_from_the_first_text() {
    let mut head = Head::new(None);
    head.note(&Turn::new(
        Voice::User,
        "Quero aceitar Pix no checkout da loja de café, com aviso do banco\nE mais.".into(),
    ));
    head.note(&Turn::new(Voice::Agent, "Feito".into()));
    assert_eq!(
        head.title,
        "Quero aceitar Pix no checkout da loja de café,…"
    );
    assert_eq!(head.excerpt, Some((Voice::Agent, "Feito".into())));
}

#[test]
fn a_lost_conversation_is_told_again() {
    let mut session = Session::restore(vec![
        Turn::new(Voice::User, "a palavra é bule".into()),
        Turn::new(Voice::Agent, "ok".into()),
    ]);
    session.write("qual a palavra?");
    let text = session.apply(Event::Lost).unwrap();
    assert!(text.contains("a palavra é bule"));
    assert!(text.ends_with("qual a palavra?"));
    assert_eq!(session.turns().len(), 3);
    assert!(!session.idle());
}

#[test]
fn an_answered_plan_stays_in_the_text() {
    let mut session = Session::default();
    session.write("planeje");
    session.apply(Event::Ask(Ask {
        id: "1".into(),
        step: Step::Plan,
        detail: "1. fazer".into(),
    }));
    session.answered();
    session.apply(Event::Text("feito".into()));
    assert_eq!(session.turns()[1].text, "1. fazer\n\nfeito");
}

#[test]
fn a_paused_session_goes_on_in_the_same_reply() {
    let mut session = Session::default();
    session.write("um");
    session.write("dois");
    session.apply(Event::Text("metade".into()));
    assert!(session.pause());
    session.apply(Event::Stopped);
    assert_eq!(session.state(), &State::Paused);
    assert!(session.proceed().is_some());
    session.apply(Event::Text("resto".into()));
    assert_eq!(session.turns().len(), 2);
    assert_eq!(session.turns()[1].text, "metade\n\nresto");
    assert_eq!(session.apply(Event::Done), Some("dois".into()));
}

#[test]
fn writing_while_paused_goes_right_away() {
    let mut session = Session::default();
    session.write("um");
    session.pause();
    session.apply(Event::Stopped);
    assert_eq!(session.write("muda de ideia"), Some("muda de ideia".into()));
}

#[test]
fn stopping_after_a_pause_leaves_it_idle() {
    let mut session = Session::default();
    assert!(!session.pause());
    session.write("um");
    session.pause();
    session.apply(Event::Stopped);
    session.halt();
    assert!(session.idle());
}
