use std::env;

const PLAIN: &str = "Terminal";
const VAGUE: [&str; 9] = [
    "", "256color", "ansi", "color", "dumb", "linux", "vt100", "vt220", "xterm",
];

pub fn name() -> String {
    let read = |key| env::var(key).unwrap_or_default();
    named(&read("TERM_PROGRAM"), &read("TERM"))
}

fn named(program: &str, term: &str) -> String {
    if !program.trim().is_empty() {
        return program.trim().to_owned();
    }
    let term = term.strip_prefix("xterm-").unwrap_or(term);
    let term = term.split('-').next().unwrap_or_default();
    let known = !VAGUE.contains(&term);
    if known { term } else { PLAIN }.to_owned()
}

#[cfg(test)]
mod tests {
    use super::named;

    #[test]
    fn a_terminal_is_called_by_its_name() {
        assert_eq!(named("ghostty", "xterm-256color"), "ghostty");
        assert_eq!(named("", "xterm-kitty"), "kitty");
        assert_eq!(named("", "foot-extra"), "foot");
        assert_eq!(named("", "xterm-256color"), "Terminal");
        assert_eq!(named("", ""), "Terminal");
    }
}
