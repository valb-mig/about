use about_core::session::Head;
use uuid::Uuid;

#[test]
fn a_branch_starts_from_what_the_session_knows() {
    let mut head = Head::new(None);
    let topic = Uuid::now_v7();
    assert_eq!(head.branch(topic, ""), None);
    head.agent = Some(Uuid::now_v7());
    head.contexts.push(topic);
    let branch = head.branch(topic, " um\ndois ").unwrap();
    assert!(branch.within(head.id));
    assert_eq!((branch.agent, &branch.contexts), (None, &head.contexts));
    let origin = branch.origin.as_ref().unwrap();
    assert_eq!(origin.agent, head.agent);
    assert!(origin.intro().ends_with("> um\n> dois"));
}

#[test]
fn a_branch_has_no_branches() {
    let mut head = Head::new(None);
    head.agent = Some(Uuid::now_v7());
    let mut branch = head.branch(Uuid::now_v7(), "").unwrap();
    branch.agent = head.agent;
    assert_eq!(branch.branch(Uuid::now_v7(), ""), None);
}
