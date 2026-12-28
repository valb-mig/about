use about_core::session::{Head, Link, Turn, Voice};
use uuid::Uuid;

fn said(text: &str, at: u64, mark: Option<&str>) -> Turn {
    Turn {
        at,
        mark: mark.map(str::to_owned),
        ..Turn::new(Uuid::nil(), Voice::Agent, text.into())
    }
}

#[test]
fn a_fork_keeps_the_name_until_the_first_message() {
    let mut main = Head::new(None);
    main.title = "Pix".into();
    main.link = Some(Link {
        agent: "claude".into(),
        id: "um".into(),
    });
    let mut fork = main.fork(&[said("ok", 5, Some("u1"))]).unwrap();
    assert_eq!((fork.title.as_str(), fork.updated), ("Pix", 5));
    assert_eq!(fork.seed, main.link);
    for text in ["Sem aviso", "Outra"] {
        fork.note(&Turn::new(Uuid::nil(), Voice::User, text.into()));
        assert_eq!(fork.title, "Sem aviso");
    }
    let told = main.fork(&[said("ok", 5, None)]).unwrap();
    assert_eq!(told.seed, None);
    let branch = main.branch(Uuid::nil(), "").unwrap();
    assert_eq!(branch.fork(&[said("ok", 5, None)]), None);
}

#[test]
fn an_old_answer_is_found_by_its_text_and_time() {
    let past = [
        said("ok", 10, Some("a")),
        said("Feito.\n\nPronto.", 20, Some("b")),
        said("ok", 30, Some("c")),
    ];
    let find = |text, at| said(text, at, None).trace(&past);
    assert_eq!(find("ok", 28).as_deref(), Some("c"));
    assert_eq!(find(" Feito. Pronto.\n", 0).as_deref(), Some("b"));
    assert_eq!(find("nunca", 10), None);
}
