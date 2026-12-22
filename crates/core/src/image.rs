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
    for part in code.chain(links).chain(text.split_whitespace()) {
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
