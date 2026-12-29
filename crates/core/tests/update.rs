use about_core::update::{Notes, Version};

#[test]
fn versions_compare_as_numbers() {
    let read = |text| Version::read(text).unwrap();
    assert_eq!(read("v0.1.7"), Version(0, 1, 7));
    assert!(read("0.1.10") > read("0.1.9"));
    assert!(read("v1.0.0") > read("0.99.99"));
    assert_eq!(read("0.1.7").to_string(), "0.1.7");
}

#[test]
fn what_is_not_a_version_is_refused() {
    for text in ["", "v1", "1.2", "1.2.3.4", "1.2.x", "desktop-v1.2.3"] {
        assert_eq!(Version::read(text), None, "{text}");
    }
}

#[test]
fn notes_split_what_is_new_from_what_was_fixed() {
    let text = "No Linux:\n\n- isto não conta\n\n## Mudanças\n\n### Novo\n\n- Uma coisa\n- Outra\n\n### Corrigido\r\n\r\n- Um erro\r\n\n### Interno\n\n- Fora\n\n## Mais\n\n### Novo\n\n- Fora também\n";
    let notes = Notes::read(text);
    assert_eq!(notes.new, ["Uma coisa", "Outra"]);
    assert_eq!(notes.fixed, ["Um erro"]);
}

#[test]
fn notes_from_before_the_format_are_empty() {
    assert!(Notes::read("## Mudanças\n\n- feat: solto\n").is_empty());
    assert!(Notes::read("").is_empty());
}
