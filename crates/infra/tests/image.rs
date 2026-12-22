use std::env::temp_dir;
use std::fs;

use about_core::store::{Place, Store as _};
use about_infra::disk::Disk;
use uuid::Uuid;

#[test]
fn a_pasted_image_never_replaces_another() {
    let root = temp_dir().join(format!("about-image-{}", Uuid::now_v7()));
    let disk = Disk::new(&root);
    let place = Place {
        profile: Uuid::now_v7(),
        thread: Uuid::now_v7(),
    };
    let session = Uuid::now_v7();
    let first = disk.save_image(place, session, "png", b"um").unwrap();
    let second = disk.save_image(place, session, "png", b"dois").unwrap();
    assert!(first.ends_with("imagem-1.png") && second.ends_with("imagem-2.png"));
    assert_eq!(fs::read(first).unwrap(), b"um");
    fs::remove_dir_all(root).unwrap();
}
