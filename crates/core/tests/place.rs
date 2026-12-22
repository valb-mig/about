use std::path::PathBuf;

use about_core::place::{link, linked, target};

fn find(name: &str) -> Option<PathBuf> {
    let known = ["/tmp/nota.txt", "src/main.rs", "/tmp/a b (1)%.md"];
    known
        .contains(&name)
        .then(|| PathBuf::from("/raiz").join(name))
}

#[test]
fn known_paths_become_links() {
    let text = "Criei `/tmp/nota.txt` e `src/main.rs:12:3`, veja /tmp/nota.txt.\n`falta.txt` não.";
    assert_eq!(
        linked(text, find),
        "Criei [`/tmp/nota.txt`](file:///tmp/nota.txt) e [`src/main.rs:12:3`](file:///raiz/src/main.rs), veja [/tmp/nota.txt](file:///tmp/nota.txt).\n`falta.txt` não."
    );
}

#[test]
fn code_blocks_links_and_open_ticks_stay_as_they_are() {
    for text in [
        "```\n/tmp/nota.txt `src/main.rs`\n```",
        "[`src/main.rs`](https://a.b)",
        "ainda escrevendo `src/main.rs",
        "sem nada",
    ] {
        assert_eq!(linked(text, find), text);
    }
}

#[test]
fn odd_names_survive_the_way_there_and_back() {
    let path = PathBuf::from("/tmp/a b (1)%20%.md");
    assert_eq!(target(&link(&path)), Some(path));
    assert_eq!(target("https://a.b"), None);
}
