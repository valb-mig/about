use std::path::{Path, PathBuf};

const SCHEME: &str = "file://";
const ESCAPES: [(char, &str); 7] = [
    ('%', "%25"),
    (' ', "%20"),
    ('<', "%3C"),
    ('>', "%3E"),
    ('(', "%28"),
    (')', "%29"),
    ('\\', "%5C"),
];
const ENDS: &[char] = &['.', ',', ';', ':', '!', '?', ')', ']', '"', '\''];

pub fn link(path: &Path) -> String {
    let escape = |letter: char| {
        let found = ESCAPES.iter().find(|(plain, _)| *plain == letter);
        found.map_or_else(|| letter.to_string(), |(_, code)| (*code).to_owned())
    };
    let path = path.to_string_lossy();
    format!("{SCHEME}{}", path.chars().map(escape).collect::<String>())
}

pub fn target(url: &str) -> Option<PathBuf> {
    let path = url.strip_prefix(SCHEME)?.to_owned();
    let path = ESCAPES.iter().rev().fold(path, |path, (plain, code)| {
        path.replace(code, &plain.to_string())
    });
    let drive = path.strip_prefix('/').filter(|path| drive(path));
    Some(PathBuf::from(drive.unwrap_or(&path)))
}

pub fn linked(text: &str, find: impl Fn(&str) -> Option<PathBuf>) -> String {
    let parts = text.split('`').collect::<Vec<_>>();
    let mut shown = String::new();
    for (index, part) in parts.iter().enumerate() {
        let code = index % 2 == 1 && index + 1 < parts.len();
        if !code {
            if index > 0 && index % 2 == 1 {
                shown.push('`');
            }
            shown.push_str(&bare(part, &find));
            continue;
        }
        let fenced = index >= 2 && parts[index - 1].is_empty() && parts[index - 2].is_empty();
        let named = part.contains(['/', '\\', '.']) && !part.contains('\n');
        let loose = !fenced && named && !parts[index - 1].ends_with('[');
        let found = if loose { find(spot(part)) } else { None };
        match found {
            Some(path) => shown.push_str(&format!("[`{part}`]({})", link(&path))),
            None => shown.push_str(&format!("`{part}`")),
        }
    }
    shown
}

fn bare(text: &str, find: &impl Fn(&str) -> Option<PathBuf>) -> String {
    let words = text.split_inclusive(char::is_whitespace).map(|word| {
        if !word.starts_with(['/', '~']) && !drive(word) {
            return word.to_owned();
        }
        let name = word.trim_end().trim_end_matches(ENDS);
        match find(name).filter(|_| name.len() > 2) {
            Some(path) => {
                let shown = name.replace('\\', "\\\\");
                format!("[{shown}]({}){}", link(&path), &word[name.len()..])
            }
            None => word.to_owned(),
        }
    });
    words.collect()
}

fn drive(text: &str) -> bool {
    let mut letters = text.chars();
    letters
        .next()
        .is_some_and(|letter| letter.is_ascii_alphabetic())
        && letters.next() == Some(':')
        && letters
            .next()
            .is_some_and(|mark| mark == '/' || mark == '\\')
}

fn spot(name: &str) -> &str {
    let number =
        |part: &str| !part.is_empty() && part.chars().all(|letter| letter.is_ascii_digit());
    let mut name = name.trim();
    while let Some((path, _)) = name.rsplit_once(':').filter(|(_, line)| number(line)) {
        name = path;
    }
    name
}
