use super::Turn;

const LONG: usize = 480;

impl Turn {
    pub fn cut(&mut self) {
        let end = self.text.len();
        if end > 0 && self.cuts.last() != Some(&end) {
            self.cuts.push(end);
        }
    }

    pub fn asides(&self) -> Vec<&str> {
        let end = self.start();
        let parts = self.parts().into_iter();
        parts
            .take_while(|(from, _)| *from < end)
            .map(|(_, part)| part)
            .collect()
    }

    pub fn answer(&self) -> &str {
        self.text[self.start()..].trim()
    }

    fn start(&self) -> usize {
        let parts = self.parts();
        let long = |(_, part): &&(usize, &str)| part.chars().count() > LONG;
        let first = parts.iter().find(long).or(parts.last());
        first.map_or(0, |(from, _)| *from)
    }

    fn parts(&self) -> Vec<(usize, &str)> {
        let ends = self.cuts.iter().copied().chain([self.text.len()]);
        let mut from = 0;
        let mut parts = Vec::new();
        for end in ends {
            let Some(part) = self.text.get(from..end) else {
                continue;
            };
            if !part.trim().is_empty() {
                parts.push((from, part.trim()));
            }
            from = end;
        }
        parts
    }
}

pub fn gist(text: &str) -> String {
    let line = text.trim().lines().next().unwrap_or_default();
    let line = line.trim_start_matches(['#', '>', '-', '*', ' ']);
    let mut code = false;
    let mut letters = line.char_indices().peekable();
    let mut end = line.len();
    while let Some((index, letter)) = letters.next() {
        code ^= letter == '`';
        let next = letters.peek().map(|(_, next)| *next);
        if !code && matches!(letter, '.' | '?' | '!') && next == Some(' ') {
            end = index + 1;
            break;
        }
    }
    named(&line[..end]).replace(['`', '*'], "")
}

fn named(text: &str) -> String {
    let mut shown = String::new();
    let mut rest = text;
    while let Some((before, name, after)) = link(rest) {
        shown.push_str(before);
        shown.push_str(name);
        rest = after;
    }
    shown + rest
}

fn link(text: &str) -> Option<(&str, &str, &str)> {
    let (head, tail) = text.split_once("](")?;
    let (before, name) = head.rsplit_once('[')?;
    let (_, after) = tail.split_once(')')?;
    Some((before, name, after))
}
