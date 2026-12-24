use std::fs::{self, File};
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::UNIX_EPOCH;

use about_core::archive::{self, Past};
use about_core::session::{Link, Turn};
use about_core::store::Kept;

use super::ID;
use super::transcript::{Record, turns};
use crate::disk::{files, loss};

const NAMED: &[u8] = br#"{"type":"custom-title""#;
const GUESSED: &[u8] = br#"{"type":"ai-title""#;
const HANDS: usize = 8;
const TITLE: usize = 120;

pub struct Archive(PathBuf);

impl Archive {
    pub fn new(root: PathBuf) -> Self {
        Self(root)
    }

    fn logs(&self) -> Vec<PathBuf> {
        let logs = files(&self.0).into_iter().flat_map(|folder| files(&folder));
        logs.filter(|path| path.extension().is_some_and(|kind| kind == "jsonl"))
            .collect()
    }
}

impl archive::Archive for Archive {
    fn list(&self) -> Vec<Past> {
        let logs = self.logs();
        let share = logs.len().div_ceil(HANDS).max(1);
        thread::scope(|scope| {
            let look = |logs: &[PathBuf]| logs.iter().filter_map(|log| glance(log)).collect();
            let hands = logs
                .chunks(share)
                .map(|logs| scope.spawn(move || look(logs)));
            let hands = hands.collect::<Vec<thread::ScopedJoinHandle<Vec<Past>>>>();
            let found = hands.into_iter().filter_map(|hand| hand.join().ok());
            found.flatten().collect()
        })
    }

    fn read(&self, id: &str) -> Kept<Vec<Turn>> {
        let named = |log: &PathBuf| log.file_stem().is_some_and(|name| name == id);
        let Some(log) = self.logs().into_iter().find(named) else {
            return Err(loss(&self.0.join(id), "a conversa não existe mais"));
        };
        let bytes = fs::read(&log).map_err(|error| loss(&log, error))?;
        let lines = bytes.split(|byte| *byte == b'\n');
        Ok(turns(&lines.filter_map(Record::parse).collect::<Vec<_>>()))
    }
}

fn glance(log: &Path) -> Option<Past> {
    let file = File::open(log).ok()?;
    let at = file.metadata().ok()?.modified().ok()?;
    let mut lines = BufReader::with_capacity(1 << 16, file);
    let (mut line, mut folder) = (Vec::new(), None);
    let (mut asked, mut answered) = (None, false);
    let (mut named, mut guessed) = (None, None);
    while lines.read_until(b'\n', &mut line).ok()? > 0 {
        if line.starts_with(NAMED) {
            named = Record::parse(&line).and_then(|record| record.custom_title);
        } else if line.starts_with(GUESSED) {
            guessed = Record::parse(&line).and_then(|record| record.ai_title);
        } else if (folder.is_none() || !answered)
            && let Some(record) = Record::parse(&line)
        {
            if !answered {
                asked = record.prompt().or(asked);
                answered = asked.is_some() && record.speaks();
            }
            folder = folder.or(record.cwd);
        }
        line.clear();
    }
    let asked = asked.filter(|_| answered)?;
    Some(Past {
        link: Link {
            agent: ID.to_owned(),
            id: log.file_stem()?.to_str()?.to_owned(),
        },
        title: named.or(guessed).unwrap_or_else(|| {
            let line = asked.lines().next().unwrap_or_default();
            line.chars().take(TITLE).collect()
        }),
        folder,
        at: at.duration_since(UNIX_EPOCH).ok()?.as_secs(),
    })
}
