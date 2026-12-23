use std::env::temp_dir;
use std::fs;
use std::io::{Error, Read as _, Write as _};
use std::net::Shutdown;
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use about_core::post::{Echo, Post, Target};
use about_core::store::Place;
use about_infra::disk::{Disk, Entry, Visit};
use about_infra::os::{UnixListener, UnixStream};
use uuid::Uuid;

struct Room(PathBuf);

impl Room {
    fn new() -> Self {
        Self(temp_dir().join(format!("about-door-{}", Uuid::now_v7())))
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn the_second_one_hands_its_folder_to_the_first() {
    let room = Room::new();
    let disk = Disk::new(&room.0);
    let Entry::First(door) = disk.knock(None) else {
        panic!("someone was already there");
    };
    let (sender, calls) = channel();
    door.answer(move |visit| {
        if let Visit::Open(folder) = visit {
            sender.send(folder).unwrap();
        }
    });
    let next = || calls.recv_timeout(Duration::from_secs(5)).unwrap();
    let folder = Path::new("/srv/mesa de som");
    assert!(matches!(disk.knock(Some(folder)), Entry::Passed));
    assert_eq!(next().as_deref(), Some(folder));
    assert!(matches!(disk.knock(None), Entry::Passed));
    assert_eq!(next(), None);
}

#[test]
fn what_a_closed_app_left_does_not_hold_the_next() {
    let (room, other) = (Room::new(), Room::new());
    let disk = Disk::new(&room.0);
    let first = disk.knock(None);
    assert!(matches!(first, Entry::First(_)));
    assert!(matches!(Disk::new(&other.0).knock(None), Entry::First(_)));
    drop(first);
    assert!(room.0.join("socket").exists());
    assert!(matches!(disk.knock(None), Entry::First(_)));
}

fn post(to: Target) -> Post {
    Post {
        to,
        text: "Olá\n\"mundo\" ❤️".into(),
        agent: Some("claude".into()),
        model: Some("haiku".into()),
        fresh: true,
        wait: true,
    }
}

fn asleep() -> Result<(), Error> {
    panic!("the app was open and got woken")
}

#[test]
fn a_message_arrives_whole_and_the_echoes_come_back() {
    let room = Room::new();
    let disk = Disk::new(&room.0);
    let Entry::First(door) = disk.knock(None) else {
        panic!("someone was already there");
    };
    let place = Place {
        profile: Uuid::now_v7(),
        thread: Uuid::now_v7(),
    };
    let echoes = [
        Echo::Sent(place, Uuid::now_v7()),
        Echo::Asking,
        Echo::Answer("duas\nlinhas".into()),
        Echo::Lost("caiu".into()),
    ];
    let (sender, posts) = channel();
    let said = echoes.clone();
    door.answer(move |visit| {
        if let Visit::Post(post, reply) = visit {
            sender.send(post).unwrap();
            said.iter().cloned().for_each(reply);
        }
    });
    let targets = [
        Target::Session(place, Uuid::now_v7()),
        Target::Thread(place),
        Target::Caller("kitty".into()),
    ];
    for sent in targets.map(post) {
        let line = disk.post(&sent, asleep).unwrap();
        assert_eq!(line.collect::<Vec<_>>(), echoes);
        assert_eq!(posts.recv_timeout(Duration::from_secs(5)).unwrap(), sent);
    }
}

#[test]
fn a_message_wakes_the_app_when_it_is_closed() {
    let room = Room::new();
    let disk = Disk::new(&room.0);
    let root = room.0.clone();
    let line = disk.post(&post(Target::Caller("kitty".into())), || {
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(200));
            let Entry::First(door) = Disk::new(root).knock(None) else {
                panic!("someone was already there");
            };
            door.answer(|visit| {
                if let Visit::Post(_, reply) = visit {
                    reply(Echo::Asking);
                }
            });
        });
        Ok(())
    });
    assert_eq!(line.unwrap().next(), Some(Echo::Asking));
}

#[test]
fn an_older_app_never_takes_a_message_for_a_folder() {
    let room = Room::new();
    fs::create_dir_all(&room.0).unwrap();
    let bell = UnixListener::bind(room.0.join("socket")).unwrap();
    let old = thread::spawn(move || {
        let mut said = Vec::new();
        bell.accept().unwrap().0.read_to_end(&mut said).unwrap();
        said
    });
    let sent = Disk::new(&room.0).post(&post(Target::Caller("kitty".into())), asleep);
    assert!(sent.is_err());
    assert!(old.join().unwrap().is_empty());
}

#[test]
fn an_older_command_still_opens_its_folder() {
    let room = Room::new();
    let Entry::First(door) = Disk::new(&room.0).knock(None) else {
        panic!("someone was already there");
    };
    let (sender, calls) = channel();
    door.answer(move |visit| {
        if let Visit::Open(folder) = visit {
            sender.send(folder).unwrap();
        }
    });
    let mut old = UnixStream::connect(room.0.join("socket")).unwrap();
    old.write_all(b"/srv/mesa").unwrap();
    old.shutdown(Shutdown::Write).unwrap();
    old.read_exact(&mut [0]).unwrap();
    drop(old);
    let folder = calls.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(folder.as_deref(), Some(Path::new("/srv/mesa")));
}

#[test]
fn quitting_waits_for_the_app_and_can_be_refused() {
    let room = Room::new();
    let disk = Disk::new(&room.0);
    assert_eq!(disk.quit(false).unwrap(), None);
    let Entry::First(door) = disk.knock(None) else {
        panic!("someone was already there");
    };
    let (sender, calls) = channel();
    door.answer(move |visit| {
        if let Visit::Quit(force, reply) = visit {
            sender.send(force).unwrap();
            if !force {
                reply(Echo::Lost("trabalhando".into()));
            }
        }
    });
    assert_eq!(disk.quit(false).unwrap().as_deref(), Some("trabalhando"));
    assert!(!calls.recv_timeout(Duration::from_secs(5)).unwrap());
}
