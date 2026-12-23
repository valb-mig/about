use about_core::image::{canvas, captioned, mentions};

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

#[test]
fn an_image_written_in_the_text_leaves_only_its_name() {
    let text = "Olha: ![Tela](/tmp/a.png) e `![x](b.png)`, ![solta e [link](c.md).";
    assert_eq!(
        captioned(text),
        "Olha: Tela e `![x](b.png)`, ![solta e [link](c.md)."
    );
}

#[test]
fn a_drawing_tells_its_own_size() {
    let sized = r#"<?xml version="1.0"?><svg stroke-width="2" width="900px" height='700'>"#;
    assert_eq!(canvas(sized), Some((900., 700.)));
    let viewed = r#"<svg width="100%" height="100%" viewBox="0 0 24 12">"#;
    assert_eq!(canvas(viewed), Some((24., 12.)));
    assert_eq!(canvas(r#"<svg viewBox="0 0 0 0">"#), None);
    assert_eq!(canvas("png"), None);
}
