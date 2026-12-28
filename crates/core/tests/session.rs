use about_core::agent::{Ask, End, Event, Kind, News, Step};
use about_core::session::{Head, Outcome, Session, State, Turn, Voice, topics};
use uuid::Uuid;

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
    assert_eq!(session.write("  oi \n", None), Some("oi".into()));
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
    assert_eq!(session.write(" \n ", None), None);
    assert!(session.turns().is_empty());
}

#[test]
fn text_written_during_work_goes_after_it() {
    let mut session = Session::default();
    session.write("um", None);
    assert_eq!(session.write("dois", None), None);
    assert_eq!(session.queue()[0].text, "dois");
    assert_eq!(
        session.apply(Event::Done),
        Some("[about] Novo tópico na mesma sessão.\n\ndois".into())
    );
    assert_eq!(session.turns().len(), 2);
    assert_eq!(session.queue().len(), 0);
}

#[test]
fn a_held_text_goes_only_when_released() {
    let mut session = Session::default();
    let topic = session.hold("um", None).unwrap();
    assert!(session.idle() && session.holding(topic) && session.turns().is_empty());
    assert_eq!(session.release(), Some("um".into()));
    assert_eq!((session.release(), session.held()), (None, None));

    session.hold("dois", Some(topic));
    assert_eq!(session.apply(Event::Done), None);
    assert_eq!(session.release(), Some("dois".into()));
}

#[test]
fn a_withdrawn_text_leaves_the_others_in_order() {
    let mut session = Session::default();
    session.write("um", None);
    session.write("dois", None);
    session.hold("três", None);
    assert_eq!(session.withdraw(0).unwrap().text, "dois");
    assert_eq!(session.held(), Some(0));
    assert_eq!(session.withdraw(0).unwrap().text, "três");
    assert_eq!((session.held(), session.withdraw(0)), (None, None));
}

#[test]
fn stopping_holds_the_queue_until_resumed() {
    let mut session = Session::default();
    session.write("um", None);
    session.write("dois", None);
    assert_eq!(session.apply(Event::Stopped), None);
    assert!(session.idle());
    let topic = session.queue()[0].topic;
    assert_eq!(
        session.resume(topic),
        Some("[about] Novo tópico na mesma sessão.\n\ndois".into())
    );
}

#[test]
fn a_waiting_topic_keeps_its_place_and_may_go_first() {
    let mut session = Session::default();
    session.write("um", None);
    session.write("dois", None);
    session.write("três", None);
    let [second, third] = [0, 1].map(|index| session.queue()[index].topic);
    assert!(session.queued(third) && !session.began(third));
    assert_eq!(session.resume(third), None);
    session.apply(Event::Stopped);
    let sent = session.resume(third).unwrap();
    assert!(sent.ends_with("\n\ntrês"), "{sent}");
    assert_eq!(session.turns()[1].topic, third);
    assert!(session.began(third) && !session.queued(third));
    let sent = session.apply(Event::Done).unwrap();
    assert!(sent.starts_with("[about] Novo tópico"), "{sent}");
    assert_eq!(session.turns()[2].topic, second);
}

#[test]
fn an_ask_waits_for_the_answer() {
    let mut session = Session::default();
    session.write("leia", None);
    session.apply(Event::Ask(ask()));
    assert_eq!(session.state(), &State::Waiting(ask()));
    session.answered();
    assert_eq!(session.state(), &State::Working(None));
}

#[test]
fn a_fault_shows_until_the_next_text() {
    let mut session = Session::default();
    session.write("um", None);
    session.apply(Event::Closed);
    assert!(session.fault().is_some());
    session.write("dois", None);
    assert_eq!(session.fault(), None);
}

#[test]
fn late_events_do_not_reopen_an_idle_session() {
    let mut session = Session::default();
    session.write("um", None);
    session.apply(Event::Stopped);
    session.apply(Event::Text("resto".into()));
    assert_eq!(session.turns().len(), 1);
    assert!(session.idle());
}

#[test]
fn a_reply_settles_only_when_it_ends() {
    let mut session = Session::default();
    session.write("um", None);
    assert_eq!(session.settled().len(), 1);
    session.apply(Event::Text("resposta".into()));
    assert_eq!(session.settled().len(), 1);
    session.write("dois", None);
    session.apply(Event::Done);
    assert_eq!(session.settled().len(), 3);
}

#[test]
fn a_head_takes_its_title_from_the_first_text() {
    let mut head = Head::new(None);
    head.note(&Turn::new(
        Uuid::now_v7(),
        Voice::User,
        "Quero aceitar Pix no checkout da loja de café, com aviso do banco\nE mais.".into(),
    ));
    head.note(&Turn::new(Uuid::now_v7(), Voice::Agent, "Feito".into()));
    assert_eq!(
        head.title,
        "Quero aceitar Pix no checkout da loja de café,…"
    );
    assert_eq!(head.excerpt, Some((Voice::Agent, "Feito".into())));
}

#[test]
fn a_lost_conversation_is_told_again() {
    let mut session = Session::restore(
        vec![
            Turn::new(Uuid::now_v7(), Voice::User, "a palavra é bule".into()),
            Turn::new(Uuid::now_v7(), Voice::Agent, "ok".into()),
        ],
        Vec::new(),
        Vec::new(),
    );
    session.write("qual a palavra?", None);
    let text = session.apply(Event::Lost).unwrap();
    assert!(text.contains("a palavra é bule"));
    assert!(text.ends_with("qual a palavra?"));
    assert_eq!(session.turns().len(), 3);
    assert!(!session.idle());
}

#[test]
fn an_answered_plan_stays_in_the_text() {
    let mut session = Session::default();
    session.write("planeje", None);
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
    session.write("um", None);
    session.write("dois", None);
    session.apply(Event::Text("metade".into()));
    assert!(session.pause());
    session.apply(Event::Stopped);
    assert_eq!(session.state(), &State::Paused);
    assert!(session.proceed().is_some());
    session.apply(Event::Text("resto".into()));
    assert_eq!(session.turns().len(), 2);
    assert_eq!(session.turns()[1].text, "metade\n\nresto");
    assert_eq!(
        session.apply(Event::Done),
        Some("[about] Novo tópico na mesma sessão.\n\ndois".into())
    );
}

#[test]
fn writing_while_paused_goes_right_away() {
    let mut session = Session::default();
    session.write("um", None);
    session.pause();
    session.apply(Event::Stopped);
    let sent = session.write("muda de ideia", None).unwrap();
    assert!(sent.ends_with("muda de ideia"));
}

#[test]
fn stopping_after_a_pause_leaves_it_idle() {
    let mut session = Session::default();
    assert!(!session.pause());
    session.write("um", None);
    session.pause();
    session.apply(Event::Stopped);
    session.halt();
    assert!(session.idle());
}

#[test]
fn an_answer_stays_in_its_topic_and_brings_it_up() {
    let mut session = Session::default();
    for text in ["som", "testes"] {
        session.write(text, None);
        session.apply(Event::Text("certo".into()));
        session.apply(Event::Done);
    }
    let (sound, tests) = (session.turns()[0].topic, session.turns()[2].topic);
    let same = session.write("roda de novo", Some(tests)).unwrap();
    assert_eq!(same, "roda de novo");
    session.apply(Event::Done);
    let back = session.write("e o trovão?", Some(sound)).unwrap();
    assert!(back.contains("começou com: som"), "{back}");
    session.apply(Event::Text("também".into()));

    let topics = topics(session.turns());
    assert_eq!(topics.len(), 2);
    assert_eq!(
        (topics[0].id, &topics[0].turns[..]),
        (sound, &[0, 1, 5, 6][..])
    );
    assert_eq!(
        (topics[1].id, &topics[1].turns[..]),
        (tests, &[2, 3, 4][..])
    );
}

#[test]
fn a_finished_errand_wakes_the_agent_in_its_topic() {
    let mut session = Session::default();
    session.write("compare", None);
    let topic = session.turns()[0].topic;
    session.apply(Event::Errand(
        "t".into(),
        News::Began(Kind::Agent, "Bancos".into()),
    ));
    session.apply(Event::Text("abri".into()));
    session.apply(Event::Done);
    session.write("outro assunto", None);
    session.apply(Event::Woke);
    session.apply(Event::Text("certo".into()));
    session.apply(Event::Done);
    session.apply(Event::Errand("t".into(), News::Ended(End::Stopped)));
    session.apply(Event::Woke);
    assert!(!session.idle());
    session.apply(Event::Text("parou".into()));
    session.apply(Event::Done);
    let last = session.turns().last().unwrap();
    assert_eq!((last.topic, last.text.as_str()), (topic, "parou"));
    assert_eq!(session.turns().len(), 5);
}

#[test]
fn a_process_leaves_when_it_ends_and_wakes_the_agent_in_its_topic() {
    let mut session = Session::default();
    let began = |id: &str| Event::Errand(id.into(), News::Began(Kind::Process, "Build".into()));
    session.write("compile", None);
    let topic = session.turns()[0].topic;
    session.apply(began("p1"));
    session.apply(began("p2"));
    session.apply(Event::Done);
    session.write("outro assunto", None);
    session.apply(Event::Done);
    let ended = News::Ended(End::Done(String::new()));
    session.apply(Event::Errand("p1".into(), ended));
    assert_eq!(session.errands().len(), 1);
    session.apply(Event::Woke);
    session.apply(Event::Text("compilou".into()));
    session.apply(Event::Done);
    assert_eq!(session.turns().last().unwrap().topic, topic);
    session.apply(Event::Closed);
    assert!(session.errands().is_empty());
}

#[test]
fn a_closed_agent_takes_its_errands() {
    let mut session = Session::default();
    session.write("compare", None);
    session.apply(Event::Errand(
        "t".into(),
        News::Began(Kind::Agent, "Bancos".into()),
    ));
    session.apply(Event::Done);
    session.apply(Event::Closed);
    assert_eq!(session.errands()[0].end, Some(End::Stopped));
}

#[test]
fn asks_made_together_are_answered_one_by_one() {
    let mut session = Session::default();
    session.write("compare", None);
    let second = Ask {
        id: "2".into(),
        ..ask()
    };
    session.apply(Event::Ask(ask()));
    session.apply(Event::Step(Step::Read("outra.png".into())));
    session.apply(Event::Text("Vou olhar.".into()));
    session.apply(Event::Ask(second.clone()));
    assert_eq!(session.state(), &State::Waiting(ask()));
    session.answered();
    assert_eq!(session.state(), &State::Waiting(second.clone()));
    session.answered();
    assert_eq!(session.state(), &State::Working(None));
    session.apply(Event::Ask(ask()));
    session.apply(Event::Ask(second));
    session.apply(Event::Stopped);
    assert!(session.idle());
}

#[test]
fn a_reply_keeps_the_tools_it_used() {
    let mut session = Session::default();
    session.write("um", None);
    session.apply(Event::Step(Step::Read("a.md".into())));
    session.apply(Event::Text("li".into()));
    session.apply(Event::Step(Step::Peers));
    session.apply(Event::Step(Step::Other(String::new())));
    session.apply(Event::Done);
    session.write("dois", None);
    session.apply(Event::Step(Step::Web("gpui.rs".into())));
    assert_eq!(session.tools(), [Step::Web("gpui.rs".into())]);
    session.apply(Event::Text("vi".into()));
    let tools = |index: usize| session.turns()[index].tools.clone();
    assert_eq!(tools(1), [Step::Read("a.md".into()), Step::Peers]);
    assert_eq!(tools(3), [Step::Web("gpui.rs".into())]);
}

#[test]
fn work_cut_by_closing_stays_pending_in_its_own_topic() {
    let mut session = Session::default();
    session.write("primeiro pedido", None);
    session.write("na fila", None);
    let first = session.turns()[0].topic;
    assert_eq!(session.unfinished(), [first]);
    session.leave();

    let queue = session.queue().iter().cloned().collect();
    let mut again = Session::restore(session.turns().to_vec(), queue, session.unfinished());
    assert!(again.idle() && again.left(first));
    assert_eq!(again.queue()[0].text, "na fila");

    let sent = again.write("outro pedido", None).unwrap();
    assert!(sent.contains("Não o retome aqui"), "{sent}");
    assert!(sent.contains("começou com: primeiro pedido"), "{sent}");
    assert!(sent.ends_with("\n\noutro pedido"), "{sent}");
    again.apply(Event::Text("feito".into()));
    assert_ne!(again.turns()[2].topic, first);
    assert!(again.left(first));

    let sent = again.apply(Event::Done).unwrap();
    assert!(!sent.contains("Não o retome aqui"), "{sent}");
    again.apply(Event::Done);
    let sent = again.retake(first).unwrap();
    assert!(sent.starts_with("[about] Voltando ao tópico que começou com: primeiro pedido"));
    again.apply(Event::Text("agora sim".into()));
    assert_eq!(again.turns().last().unwrap().topic, first);
    assert!(!again.left(first));
}

#[test]
fn a_paused_topic_is_left_pending_by_another_one() {
    let mut session = Session::default();
    session.write("um", None);
    let first = session.turns()[0].topic;
    session.pause();
    session.apply(Event::Stopped);
    let sent = session.write("dois", None).unwrap();
    assert!(sent.contains("Não o retome aqui"), "{sent}");
    assert!(session.left(first));
    session.dismiss(first);
    assert!(!session.left(first));
}

#[test]
fn stopping_leaves_nothing_pending() {
    let mut session = Session::default();
    session.write("um", None);
    session.apply(Event::Stopped);
    assert!(session.unfinished().is_empty());
    session.write("dois", None);
    session.apply(Event::Closed);
    assert_eq!(session.unfinished(), [session.turns()[1].topic]);
}

#[test]
fn a_message_is_answered_when_its_own_turn_ends() {
    let mut session = Session::default();
    session.write("um", None);
    let topic = session.turns()[0].topic;
    let from = session.turns().len();
    session.write(" dois ", Some(topic));
    session.write("três", Some(topic));
    let outcome = |session: &Session| session.outcome(topic, " dois ", from);
    session.apply(Event::Text("resposta do um".into()));
    assert_eq!(outcome(&session), Outcome::Pending);
    session.apply(Event::Done);
    session.apply(Event::Text("resposta do dois".into()));
    assert_eq!(outcome(&session), Outcome::Pending);
    session.apply(Event::Done);
    session.apply(Event::Text("resposta do três".into()));
    let answered = Outcome::Answered("resposta do dois".into());
    assert_eq!(outcome(&session), answered);
    session.apply(Event::Done);
    assert_eq!(outcome(&session), answered);
}

#[test]
fn a_message_that_was_cut_or_failed_says_so() {
    let mut session = Session::default();
    session.write("um", None);
    let topic = session.turns()[0].topic;
    assert!(session.pause());
    session.apply(Event::Stopped);
    assert_eq!(session.outcome(topic, "um", 0), Outcome::Pending);
    session.write("outro assunto", None);
    let cut = session.outcome(topic, "um", 0);
    assert!(matches!(cut, Outcome::Failed(_)));

    let last = session.turns()[1].topic;
    session.apply(Event::Failed("sem crédito".into()));
    let failed = session.outcome(last, "outro assunto", 0);
    assert_eq!(failed, Outcome::Failed("sem crédito".into()));
}
