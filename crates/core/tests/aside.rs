use about_core::agent::{Event, Step};
use about_core::session::{Session, Turn, gist};

fn told(parts: &[&str]) -> Turn {
    let mut session = Session::default();
    session.write("oi", None);
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            session.apply(Event::Step(Step::Run("Listar".into())));
            session.apply(Event::Step(Step::Run("Ver".into())));
            session.apply(Event::Text("\n\n".into()));
        }
        session.apply(Event::Text((*part).into()));
    }
    session.apply(Event::Done);
    session.turns()[1].clone()
}

#[test]
fn what_comes_before_the_last_tool_is_apart_from_the_answer() {
    let turn = told(&["Vou ver.", "Achei.", "Pronto.\n\nFicou bom."]);
    assert_eq!(turn.asides(), ["Vou ver.", "Achei."]);
    assert_eq!(turn.answer(), "Pronto.\n\nFicou bom.");
}

#[test]
fn an_answer_without_tools_is_whole() {
    let turn = told(&["Pronto."]);
    assert!(turn.asides().is_empty());
    assert_eq!(turn.answer(), "Pronto.");
}

#[test]
fn a_reply_that_ends_in_a_tool_answers_with_its_last_words() {
    let turn = told(&["Vou ver.", "Achei.", ""]);
    assert_eq!(turn.asides(), ["Vou ver."]);
    assert_eq!(turn.answer(), "Achei.");
}

#[test]
fn a_long_passage_is_never_put_apart() {
    let long = "palavra ".repeat(80);
    let turn = told(&["Vou ver.", &long, "Mais um.", "Pronto."]);
    assert_eq!(turn.asides(), ["Vou ver."]);
    assert!(turn.answer().starts_with("palavra"));
    assert!(turn.answer().ends_with("Pronto."));
}

#[test]
fn the_gist_is_the_first_sentence_without_marks() {
    let cases = [
        ("Achei. Agora corrijo.", "Achei."),
        ("Usa a 0.1.6 ainda", "Usa a 0.1.6 ainda"),
        (
            "Só em `a. b` e **nada** mais! Sigo.",
            "Só em a. b e nada mais!",
        ),
        ("## Plano\nTexto", "Plano"),
        (
            "Está em [motion.rs](/a/motion.rs). Leio.",
            "Está em motion.rs.",
        ),
        ("Uma lista[1] só", "Uma lista[1] só"),
    ];
    for (text, short) in cases {
        assert_eq!(gist(text), short);
    }
}
