use std::cell::RefCell;
use std::env::temp_dir;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use about_core::update::{Asset, Slip, Supply as _, Version, Way};
use about_infra::supply::{Github, read};
use uuid::Uuid;

const HELLO: &str = "sha256:2CF24DBA5FB0A30E26E83B2AC5B9E29E1B161E5C1FA7425E73043362938B9824";

struct Room(PathBuf);

impl Room {
    fn new() -> Self {
        let room = temp_dir().join(format!("about-supply-{}", Uuid::now_v7()));
        fs::create_dir_all(&room).unwrap();
        fs::write(room.join("origem"), "hello").unwrap();
        Self(room)
    }

    fn supply(&self) -> Github {
        Github::new(Way::Page, self.0.join("update"))
    }

    fn asset(&self, from: &str, digest: Option<&str>) -> Asset {
        let path = self.0.join(from).to_string_lossy().replace('\\', "/");
        Asset {
            name: "about.tar.gz".into(),
            url: format!("file:///{}", path.trim_start_matches('/')),
            size: 5,
            digest: digest.map(str::to_owned),
        }
    }

    fn left(&self) -> bool {
        self.0.join("update/about.tar.gz").exists()
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn only_published_releases_count() {
    let text = r###"[
        {"tag_name": "v0.3.0", "html_url": "p3", "draft": true, "body": null, "assets": []},
        {"tag_name": "v0.2.1", "html_url": "p2", "prerelease": true, "assets": []},
        {"tag_name": "outra", "html_url": "p1", "assets": []},
        {"tag_name": "v0.2.0", "html_url": "p0", "draft": false, "prerelease": false,
         "body": "## Mudanças\n\n### Novo\n\n- Uma coisa\n",
         "assets": [{"name": "a", "browser_download_url": "u", "size": 7, "digest": "sha256:x"},
                    {"name": "b", "browser_download_url": "u", "size": 8}]}
    ]"###;
    let found = read(text);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].version, Version(0, 2, 0));
    assert_eq!(found[0].notes.new, ["Uma coisa"]);
    assert_eq!(found[0].asset("a").unwrap().size, 7);
    assert_eq!(found[0].asset("b").unwrap().digest, None);
    assert!(read("sem rede").is_empty());
}

#[test]
fn a_download_that_matches_is_kept() {
    let room = Room::new();
    let told = RefCell::new(Vec::new());
    let tell = |size| told.borrow_mut().push(size);
    let asset = room.asset("origem", Some(HELLO));
    let file = room.supply().fetch(&asset, &tell, &AtomicBool::new(false));
    assert_eq!(fs::read_to_string(file.unwrap()).unwrap(), "hello");
    assert!(!told.borrow().is_empty());
    room.supply().sweep();
    assert!(!room.left());
}

#[test]
fn a_download_that_does_not_match_is_erased() {
    let room = Room::new();
    let wrong = format!("sha256:{}", "0".repeat(64));
    for digest in [Some(wrong.as_str()), Some("md5:x"), None] {
        let asset = room.asset("origem", digest);
        let got = room
            .supply()
            .fetch(&asset, &|_| {}, &AtomicBool::new(false));
        assert_eq!(got, Err(Slip::Digest));
        assert!(!room.left());
    }
}

#[test]
fn a_download_that_fails_or_is_halted_leaves_nothing() {
    let room = Room::new();
    let asset = room.asset("sumiu", Some(HELLO));
    let got = room
        .supply()
        .fetch(&asset, &|_| {}, &AtomicBool::new(false));
    assert_eq!(got, Err(Slip::Fetch));
    let asset = room.asset("origem", Some(HELLO));
    let got = room.supply().fetch(&asset, &|_| {}, &AtomicBool::new(true));
    assert_eq!(got, Err(Slip::Halted));
    assert!(!room.left());
}
