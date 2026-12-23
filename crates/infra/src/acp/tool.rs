use std::path::Path;

use about_core::agent::Step;
use serde_json::Value;

use crate::tools;

const INNER: [&str; 2] = ["todowrite", "todoread"];
const PATHS: [&str; 4] = ["filePath", "filepath", "file_path", "path"];

#[derive(Clone, Debug, Default)]
pub struct Tool {
    title: String,
    kind: String,
    input: Value,
    place: String,
    pub told: bool,
}

impl Tool {
    pub fn learn(&mut self, update: &Value) {
        let text = |key: &str| update[key].as_str().unwrap_or_default().to_owned();
        if self.title.is_empty() {
            self.title = text("title");
        }
        if self.kind.is_empty() {
            self.kind = text("kind");
        }
        if filled(&update["rawInput"]) {
            self.input = update["rawInput"].clone();
        }
        if let Some(place) = update["locations"][0]["path"].as_str() {
            self.place = place.to_owned();
        }
    }

    pub fn known(&self) -> bool {
        filled(&self.input) || !self.place.is_empty()
    }

    pub fn step(&self) -> Step {
        if let Some(own) = self.title.strip_prefix(tools::NAME) {
            match own.trim_start_matches(|letter: char| !letter.is_alphanumeric()) {
                "sessions" => return Step::Peers,
                "propose_context" => return Step::Propose(self.field(&["name"])),
                _ => {}
            }
        }
        if INNER.contains(&self.title.as_str()) {
            return Step::Other(String::new());
        }
        let named = |text: String| match text.is_empty() {
            true => self.title.clone(),
            false => text,
        };
        match self.kind.as_str() {
            "read" => Step::Read(self.file()),
            "edit" | "delete" | "move" => Step::Edit(self.file()),
            "execute" => Step::Run(named(self.field(&["description"]))),
            "search" => Step::Search(named(self.field(&["pattern", "query"]))),
            "fetch" => Step::Web(named(self.field(&["query", "url"]))),
            _ if self.title == "task" => Step::Delegate(self.field(&["description"])),
            _ => Step::Other(self.title.clone()),
        }
    }

    pub fn detail(&self) -> String {
        let said = self.field(&["command"]);
        let said = Some(said).filter(|said| !said.is_empty());
        said.or_else(|| Some(self.path()).filter(|path| !path.is_empty()))
            .unwrap_or_else(|| self.field(&["url", "pattern", "query", "name"]))
    }

    fn path(&self) -> String {
        let path = self.field(&PATHS);
        if path.is_empty() {
            self.place.clone()
        } else {
            path
        }
    }

    fn file(&self) -> String {
        let path = self.path();
        let name = Path::new(&path).file_name();
        name.map_or(path.clone(), |name| name.to_string_lossy().into_owned())
    }

    fn field(&self, keys: &[&str]) -> String {
        let mut values = keys.iter().filter_map(|key| self.input[*key].as_str());
        values.next().unwrap_or_default().to_owned()
    }
}

fn filled(input: &Value) -> bool {
    input.as_object().is_some_and(|input| !input.is_empty())
}
