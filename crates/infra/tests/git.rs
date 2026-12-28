use std::env::temp_dir;
use std::fs;
use std::path::Path;
use std::process::Command;

use about_core::drift::Drift;
use about_infra::git::{drift, rooted};
use uuid::Uuid;

fn git(folder: &Path, args: &[&str]) {
    let mut command = Command::new("git");
    command.arg("-C").arg(folder);
    command.args([
        "-c",
        "user.name=a",
        "-c",
        "user.email=a@a",
        "-c",
        "commit.gpgsign=false",
    ]);
    assert!(command.args(args).output().unwrap().status.success());
}

#[test]
fn a_folder_tells_what_changed_since_the_last_commit() {
    let room = temp_dir().join(format!("about-git-{}", Uuid::now_v7()));
    let inner = room.join("dentro");
    fs::create_dir_all(&inner).unwrap();
    assert_eq!((rooted(&room), drift(&room)), (false, None));

    git(&room, &["init"]);
    for name in ["fica", "muda", "some", "troca"] {
        fs::write(room.join(name), format!("{name}\n")).unwrap();
    }
    fs::write(inner.join("nota"), "nota\n").unwrap();
    git(&room, &["add", "."]);
    git(&room, &["commit", "-m", "um"]);
    assert_eq!(
        (rooted(&room), drift(&room)),
        (true, Some(Drift::default()))
    );

    fs::write(room.join("muda"), "outra\n").unwrap();
    fs::remove_file(room.join("some")).unwrap();
    fs::write(room.join("com espaço"), "").unwrap();
    fs::write(room.join("pronto"), "").unwrap();
    git(&room, &["add", "pronto"]);
    git(&room, &["mv", "troca", "trocada"]);
    let all = Drift {
        added: 2,
        changed: 2,
        removed: 1,
    };
    assert_eq!(drift(&room), Some(all));
    assert_eq!(
        (rooted(&inner), drift(&inner)),
        (false, Some(Drift::default()))
    );
    fs::remove_dir_all(room).unwrap();
}
