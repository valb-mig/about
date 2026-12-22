use about_core::image::mentions;

#[test]
fn images_are_found_however_they_are_written() {
    let text = "Salvei em `arte final/capa.png` e em **icone.SVG**.\n\n![tela](fotos/a%20b.jpg) e \"/tmp/x.webp\", mais ~/y.gif.";
    let found = mentions(text);
    for name in [
        "arte final/capa.png",
        "fotos/a b.jpg",
        "icone.SVG",
        "/tmp/x.webp",
        "~/y.gif",
    ] {
        assert!(found.iter().any(|item| item == name), "{name}: {found:?}");
    }
}

#[test]
fn a_name_is_found_once_and_other_files_are_not() {
    assert_eq!(mentions("`a.png` e a.png, main.rs, png"), ["a.png"]);
}
