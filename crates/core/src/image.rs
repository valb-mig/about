use std::path::Path;

const KINDS: [&str; 6] = ["png", "jpg", "jpeg", "webp", "gif", "svg"];
const OPENING: &[char] = &['"', '\'', '(', '[', '<', '*', '_'];
const CLOSING: &[char] = &[
    '"', '\'', ')', ']', '>', '*', '_', ',', ';', ':', '!', '?', '.',
];

pub fn drawn(path: &Path) -> bool {
    let kind = path.extension().and_then(|kind| kind.to_str());
    kind.is_some_and(|kind| KINDS.contains(&kind.to_lowercase().as_str()))
}

pub fn mentions(text: &str) -> Vec<String> {
    let code = text.split('`').skip(1).step_by(2);
    let links = text.split("](").skip(1);
    let links = links.filter_map(|rest| rest.split_once(')').map(|(target, _)| target));
    let mut found = Vec::new();
    let parts = code.chain(links).chain(text.split_whitespace());
    for part in parts.filter(|part| part.contains('.')) {
        let part = part.trim_matches('`').trim_start_matches(OPENING);
        let part = part.trim_end_matches(CLOSING);
        let part = part.strip_prefix("file://").unwrap_or(part);
        let name = part.replace("%20", " ");
        if drawn(Path::new(&name)) && !found.contains(&name) {
            found.push(name);
        }
    }
    found
}

pub fn captioned(text: &str) -> String {
    let parts = text.split('`').enumerate();
    let parts = parts.map(|(index, part)| match index % 2 {
        0 => captions(part),
        _ => part.to_owned(),
    });
    parts.collect::<Vec<_>>().join("`")
}

fn captions(text: &str) -> String {
    let mut shown = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("![") {
        let image = after
            .split_once("](")
            .and_then(|(name, tail)| Some((name, tail.split_once(')')?)));
        shown.push_str(before);
        match image {
            Some((name, (target, tail))) if drawn(Path::new(target)) => {
                shown.push_str(name);
                rest = tail;
            }
            _ => {
                shown.push_str("![");
                rest = after;
            }
        }
    }
    shown + rest
}

pub fn canvas(svg: &str) -> Option<(f32, f32)> {
    let (_, tag) = svg.split_once("<svg")?;
    let (tag, _) = tag.split_once('>')?;
    let value = |name: &str| {
        let mut parts = tag.split(['"', '\'']);
        std::iter::from_fn(|| Some((parts.next()?, parts.next()?)))
            .find(|(key, _)| key.trim() == format!("{name}="))
            .map(|(_, value)| value)
    };
    let side = |name: &str| value(name)?.trim_end_matches("px").parse::<f32>().ok();
    let view = || {
        let view = value("viewBox")?.split([' ', ',']);
        let sides = view.filter_map(|side| side.parse::<f32>().ok());
        let sides = sides.collect::<Vec<_>>();
        Some((*sides.get(2)?, *sides.get(3)?))
    };
    let size = side("width").zip(side("height")).or_else(view);
    size.filter(|(width, height)| *width > 0. && *height > 0.)
}
