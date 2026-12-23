use std::env::temp_dir;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::time::Duration;

use about_infra::disk::{Disk, Entry};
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
    door.answer(move |folder| sender.send(folder).unwrap());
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
