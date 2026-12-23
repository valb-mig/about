use about_core::session::{Head, Link};
use uuid::Uuid;

fn link() -> Link {
    Link {
        agent: "claude".into(),
        id: "conversa".into(),
    }
}

#[test]
fn a_branch_starts_from_what_the_session_knows() {
    let mut head = Head::new(None);
    let topic = Uuid::now_v7();
    assert_eq!(head.branch(topic, ""), None);
    head.link = Some(link());
    head.contexts.push(topic);
    let branch = head.branch(topic, " um\ndois ").unwrap();
    assert!(branch.within(head.id));
    assert_eq!((&branch.link, &branch.contexts), (&None, &head.contexts));
    let origin = branch.origin.as_ref().unwrap();
    assert_eq!(origin.link, head.link);
    assert!(origin.intro().ends_with("> um\n> dois"));
}

#[test]
fn a_branch_has_no_branches() {
    let mut head = Head::new(None);
    head.link = Some(link());
    let mut branch = head.branch(Uuid::now_v7(), "").unwrap();
    branch.link = head.link.clone();
    assert_eq!(branch.branch(Uuid::now_v7(), ""), None);
}
