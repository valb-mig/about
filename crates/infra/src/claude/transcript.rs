use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use about_core::agent::Step;
use about_core::session::{Turn, Voice};
use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::Value;
use toml::value::Datetime;
use uuid::Uuid;

use super::ID;
use super::reader::step;
use super::wire::Block;

const HUMAN: &str = "human";
pub const SYNTHETIC: &str = "<synthetic>";
const COMMAND: &str = "<command-name>";
const OWN: &str = "[about]";
const PICTURE: &str = "[imagem]";
const NOISE: [&str; 6] = [
    "<ide_",
    "<system-reminder>",
    "<local-command-",
    "<task-notification>",
    "<bash-",
    "[Request interrupted by user",
];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    #[serde(default, rename = "type")]
    kind: String,
    uuid: Option<String>,
    parent_uuid: Option<String>,
    logical_parent_uuid: Option<String>,
    timestamp: Option<String>,
    #[serde(default)]
    is_meta: bool,
    #[serde(default)]
    is_sidechain: bool,
    #[serde(default)]
    is_compact_summary: bool,
    tool_use_result: Option<IgnoredAny>,
    #[serde(default)]
    origin: Value,
    #[serde(default)]
    message: Value,
    #[serde(default)]
    attachment: Value,
    pub cwd: Option<PathBuf>,
    pub custom_title: Option<String>,
    pub ai_title: Option<String>,
}

struct Exchange {
    asked: Turn,
    reply: Turn,
}

impl Record {
    pub fn parse(line: &[u8]) -> Option<Self> {
        serde_json::from_slice(line).ok()
    }

    pub fn prompt(&self) -> Option<String> {
        if self.is_meta || self.is_sidechain || self.is_compact_summary {
            return None;
        }
        let (origin, content) = match self.kind.as_str() {
            "user" if self.tool_use_result.is_none() => (&self.origin, &self.message["content"]),
            "attachment" if self.waited() => {
                (&self.attachment["origin"], &self.attachment["prompt"])
            }
            _ => return None,
        };
        if origin["kind"].as_str().is_some_and(|kind| kind != HUMAN) {
            return None;
        }
        let blocks = blocks(content);
        let texts = blocks.iter().filter_map(|block| match block {
            Block::Text { text } => said(text),
            _ => None,
        });
        let text = texts.collect::<Vec<_>>().join("\n\n");
        let drawn = blocks.iter().any(|block| matches!(block, Block::Image {}));
        match text.is_empty() {
            true => drawn.then(|| PICTURE.to_owned()),
            false => Some(text),
        }
    }

    fn waited(&self) -> bool {
        let is = |key: &str, value: &str| self.attachment[key] == value;
        let meta = self.attachment["isMeta"] == true;
        is("type", "queued_command") && is("commandMode", "prompt") && !meta
    }

    pub fn speaks(&self) -> bool {
        self.kind == "assistant" && !self.is_sidechain && self.message["model"] != SYNTHETIC
    }

    fn at(&self) -> u64 {
        self.timestamp.as_deref().and_then(moment).unwrap_or(0)
    }
}

pub fn turns(records: &[Record]) -> Vec<Turn> {
    let kept = lineage(records);
    let mut exchanges: Vec<Exchange> = Vec::new();
    let mut live = false;
    for (index, record) in records.iter().enumerate() {
        if let Some(text) = record.prompt() {
            live = kept.contains(&index);
            if live {
                exchanges.push(Exchange::new(text, record.at()));
            }
        } else if live
            && record.speaks()
            && let Some(exchange) = exchanges.last_mut()
        {
            exchange.hear(record);
        }
    }
    exchanges.into_iter().flat_map(Exchange::turns).collect()
}

impl Exchange {
    fn new(text: String, at: u64) -> Self {
        let topic = Uuid::now_v7();
        let turn = |voice, text| Turn {
            at,
            ..Turn::new(topic, voice, text)
        };
        Self {
            asked: turn(Voice::User, text),
            reply: Turn {
                agent: Some(ID.to_owned()),
                ..turn(Voice::Agent, String::new())
            },
        }
    }

    fn hear(&mut self, record: &Record) {
        let reply = &mut self.reply;
        reply.at = record.at();
        for block in blocks(&record.message["content"]) {
            match block {
                Block::Text { text } if !text.trim().is_empty() => {
                    if !reply.text.is_empty() {
                        reply.text.push_str("\n\n");
                    }
                    reply.text.push_str(text.trim());
                    reply.mark.clone_from(&record.uuid);
                }
                Block::ToolUse { name, input } => {
                    if let Some(step) = Some(step(&name, &input)).filter(Step::tool) {
                        reply.cut();
                        reply.tools.push(step);
                    }
                }
                _ => {}
            }
        }
    }

    fn turns(self) -> impl Iterator<Item = Turn> {
        let answered = !self.reply.text.is_empty();
        let asked = Some(self.asked).filter(|asked| answered || !asked.text.starts_with('/'));
        asked.into_iter().chain(answered.then_some(self.reply))
    }
}

fn lineage(records: &[Record]) -> HashSet<usize> {
    let places = records.iter().enumerate();
    let places = places.filter_map(|(index, record)| Some((record.uuid.as_deref()?, index)));
    let places = places.collect::<HashMap<_, _>>();
    let mut kept = HashSet::new();
    let mut next = records
        .iter()
        .rposition(|record| !record.is_sidechain && ["user", "assistant"].contains(&&*record.kind));
    while let Some(index) = next.filter(|index| kept.insert(*index)) {
        let record = &records[index];
        let parent = record.parent_uuid.as_ref();
        let parent = parent.or(record.logical_parent_uuid.as_ref());
        let parent = parent.and_then(|parent| places.get(parent.as_str()));
        next = parent.copied().or(index.checked_sub(1));
    }
    kept
}

fn blocks(content: &Value) -> Vec<Block> {
    match content {
        Value::String(text) => vec![Block::Text { text: text.clone() }],
        Value::Array(blocks) => {
            let blocks = blocks.iter().map(Block::deserialize);
            blocks.filter_map(Result::ok).collect()
        }
        _ => Vec::new(),
    }
}

fn said(text: &str) -> Option<String> {
    let parts = text.trim().split("\n\n");
    let parts = parts.skip_while(|part| part.starts_with(OWN));
    let text = parts.collect::<Vec<_>>().join("\n\n");
    if text.is_empty() || NOISE.iter().any(|noise| text.starts_with(noise)) {
        return None;
    }
    if !text.starts_with(COMMAND) {
        return Some(text);
    }
    let command = [tagged(&text, "command-name"), tagged(&text, "command-args")];
    Some(command.join(" ").trim().to_owned())
}

fn tagged<'a>(text: &'a str, tag: &str) -> &'a str {
    let rest = text.split_once(&format!("<{tag}>"));
    let inner = rest.and_then(|(_, rest)| rest.split_once(&format!("</{tag}>")));
    inner.map_or("", |(inner, _)| inner.trim())
}

fn moment(text: &str) -> Option<u64> {
    let stamp = text.parse::<Datetime>().ok()?;
    let (date, time) = (stamp.date?, stamp.time?);
    let (month, day) = (u64::from(date.month), u64::from(date.day));
    let year = u64::from(date.year) - u64::from(month <= 2);
    let days = year * 365 + year / 4 - year / 100 + year / 400;
    let days = (days + (153 * ((month + 9) % 12) + 2) / 5 + day).checked_sub(719_469)?;
    let minutes = (days * 24 + u64::from(time.hour)) * 60 + u64::from(time.minute);
    Some(minutes * 60 + u64::from(time.second.unwrap_or(0)))
}
