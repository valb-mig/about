use std::env::temp_dir;
use std::path::{Path, PathBuf};

use about_core::attached::Attached;

#[test]
fn the_session_comes_before_the_thread() {
    let (own, shared) = (temp_dir(), PathBuf::from("/"));
    let attached = Attached::gather(
        &["/etc/hostname".into(), own.clone()],
        &[shared.clone(), own.clone()],
    );
    assert_eq!(attached.root(), Some(own.as_path()));
    assert_eq!(attached.reach(), [shared]);
}

#[test]
fn only_what_was_attached_is_covered() {
    let attached = Attached::gather(&["/etc/hostname".into()], &["/srv/loja".into()]);
    assert!(attached.covers(Path::new("/etc/hostname")));
    assert!(attached.covers(Path::new("/srv/loja/src/main.rs")));
    assert!(!attached.covers(Path::new("/srv/loja-velha/a")));
    assert!(!attached.covers(Path::new("/srv/loja/../segredo")));
    assert!(!attached.covers(Path::new("/etc/passwd")));
}

#[test]
fn the_agent_hears_about_files_only_when_they_change() {
    let none = Attached::default();
    let one = Attached::gather(&["/etc/hostname".into()], &[]);
    assert_eq!(none.notice(&none, "oi"), "oi");
    assert_eq!(one.notice(&one, "oi"), "oi");
    assert!(one.notice(&none, "oi").contains("- /etc/hostname"));
    assert!(one.notice(&none, "oi").ends_with("oi"));
    assert!(none.notice(&one, "oi").contains("Nenhum"));
}
