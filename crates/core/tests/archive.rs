use about_core::archive::Past;
use about_core::session::{Head, Link, Turn, Voice};
use uuid::Uuid;

fn past() -> Past {
    Past {
        link: Link {
            agent: "claude".into(),
            id: "conversa".into(),
        },
        title: "Escolha do Grão".into(),
        folder: Some("/srv/cafe/graos".into()),
        at: 7,
    }
}

#[test]
fn a_search_looks_at_the_title_and_the_folder() {
    let past = past();
    assert!(past.answers("") && past.answers("grão escolha") && past.answers("CAFE"));
    assert!(!past.answers("grão chá"));
}

#[test]
fn a_conversation_belongs_to_the_folders_above_it() {
    let past = past();
    assert!(past.inside(&["/srv/cha".into(), "/srv/cafe".into()]));
    assert!(!past.inside(&["/srv/caf".into()]) && !past.inside(&[]));
}

#[test]
fn an_import_keeps_where_it_came_from_and_can_branch_before_going_on() {
    let topic = Uuid::now_v7();
    let mut reply = Turn::new(topic, Voice::Agent, "Catuaí.".into());
    reply.at = 9;
    let head = Head::import(
        &past(),
        &[Turn::new(topic, Voice::User, "Qual?".into()), reply],
    );
    assert_eq!((&*head.title, head.updated), ("Escolha do Grão", 9));
    assert_eq!(head.excerpt, Some((Voice::Agent, "Catuaí.".into())));
    assert_eq!((&head.link, head.root()), (&None, Some(&past().link)));
    assert_eq!(
        head.attached,
        ["/srv/cafe/graos"].map(std::path::PathBuf::from)
    );
    let branch = head.branch(topic, "").unwrap();
    assert_eq!(branch.links().collect::<Vec<_>>(), [&past().link]);
}
