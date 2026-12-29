use std::collections::BTreeMap;
use std::ops::Not;
use std::path::PathBuf;

use about_core::agent::{Effort, Engine, Load, Mode, Step, Tuning};
use about_core::context::{Context, Known, Proposal};
use about_core::frame::{Area, Frame};
use about_core::profile::Profile;
use about_core::session::{Head, Link, Origin, Queued, Trunk, Turn, Voice};
use about_core::thread::{Folder, Thread};
use about_core::tone::Tone;
use about_core::update::{Marks, Version};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::claude;

fn first() -> String {
    claude::ID.to_owned()
}

pub fn word(tone: Tone) -> &'static str {
    match tone {
        Tone::System => "system",
        Tone::Light => "light",
        Tone::Dark => "dark",
    }
}

pub fn tone(text: &str) -> Tone {
    let known = Tone::ALL.into_iter().find(|tone| word(*tone) == text);
    known.unwrap_or_default()
}

#[derive(Deserialize, Serialize)]
pub struct FrameRecord {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    #[serde(default)]
    maximized: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    screen: Option<Uuid>,
}

impl From<&Frame> for FrameRecord {
    fn from(frame: &Frame) -> Self {
        let Area {
            x,
            y,
            width,
            height,
        } = frame.area;
        Self {
            x,
            y,
            width,
            height,
            maximized: frame.maximized,
            screen: frame.screen,
        }
    }
}

impl From<FrameRecord> for Frame {
    fn from(record: FrameRecord) -> Self {
        Self {
            area: Area {
                x: record.x,
                y: record.y,
                width: record.width,
                height: record.height,
            },
            maximized: record.maximized,
            screen: record.screen,
        }
    }
}

#[derive(Deserialize, Serialize)]
pub struct MarksRecord {
    #[serde(skip_serializing_if = "Option::is_none")]
    ran: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    later: Option<String>,
}

impl From<&Marks> for MarksRecord {
    fn from(marks: &Marks) -> Self {
        Self {
            ran: marks.ran.map(|version| version.to_string()),
            later: marks.later.map(|version| version.to_string()),
        }
    }
}

impl From<MarksRecord> for Marks {
    fn from(record: MarksRecord) -> Self {
        let read = |text: Option<String>| Version::read(&text?);
        Self {
            ran: read(record.ran),
            later: read(record.later),
        }
    }
}

#[derive(Deserialize, Serialize)]
pub struct ProfileRecord {
    name: String,
    #[serde(default)]
    tint: usize,
    #[serde(default)]
    inherit: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    tuning: Option<TuningRecord>,
}

#[derive(Deserialize, Serialize)]
pub struct ThreadRecord {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    caller: Option<String>,
    #[serde(default)]
    attached: Vec<PathBuf>,
    #[serde(default)]
    folders: Vec<FolderRecord>,
}

#[derive(Deserialize, Serialize)]
struct FolderRecord {
    id: Uuid,
    name: String,
}

#[derive(Deserialize, Serialize)]
pub struct HeadRecord {
    title: String,
    #[serde(default)]
    updated: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    attached: Vec<PathBuf>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    hidden: Vec<PathBuf>,
    #[serde(default, skip_serializing_if = "Not::not")]
    warned: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    contexts: Vec<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    agent: Option<String>,
    #[serde(default = "first")]
    by: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    seed: Option<SeedRecord>,
    #[serde(skip_serializing_if = "Option::is_none")]
    folder: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tuning: Option<TuningRecord>,
    #[serde(skip_serializing_if = "Option::is_none")]
    excerpt: Option<ExcerptRecord>,
    #[serde(skip_serializing_if = "Option::is_none")]
    origin: Option<OriginRecord>,
    #[serde(skip_serializing_if = "Option::is_none")]
    trunk: Option<TrunkRecord>,
    #[serde(skip_serializing_if = "Option::is_none")]
    after: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    load: Option<LoadRecord>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    known: Vec<KnownRecord>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    left: Vec<Uuid>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    queue: Vec<QueuedRecord>,
}

#[derive(Deserialize, Serialize)]
struct QueuedRecord {
    text: String,
    #[serde(default = "Uuid::now_v7")]
    topic: Uuid,
}

#[derive(Deserialize, Serialize)]
struct LoadRecord {
    used: u64,
    size: u64,
    #[serde(default, skip_serializing_if = "Not::not")]
    full: bool,
}

pub type Rooms = BTreeMap<String, BTreeMap<String, u64>>;

#[derive(Deserialize, Serialize)]
struct SeedRecord {
    agent: String,
    by: String,
}

#[derive(Deserialize, Serialize)]
struct OriginRecord {
    session: Uuid,
    topic: Uuid,
    #[serde(default)]
    passage: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    agent: Option<String>,
    #[serde(default = "first")]
    by: String,
}

#[derive(Deserialize, Serialize)]
struct TrunkRecord {
    session: Uuid,
    title: String,
    turns: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    mark: Option<String>,
}

#[derive(Deserialize, Serialize)]
struct ExcerptRecord {
    voice: VoiceRecord,
    text: String,
}

#[derive(Deserialize, Serialize)]
pub struct TurnRecord {
    #[serde(skip_serializing_if = "Option::is_none")]
    topic: Option<Uuid>,
    voice: VoiceRecord,
    text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    cuts: Vec<usize>,
    #[serde(default)]
    at: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    agent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    effort: Option<EffortRecord>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tools: Vec<ToolRecord>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mark: Option<String>,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum VoiceRecord {
    User,
    Agent,
}

impl ProfileRecord {
    pub fn restore(self, id: Uuid, manner: String) -> Profile {
        Profile {
            id,
            name: self.name,
            manner,
            tint: self.tint,
            inherit: self.inherit,
            tuning: self.tuning.map(Into::into),
        }
    }
}

impl From<&Profile> for ProfileRecord {
    fn from(profile: &Profile) -> Self {
        Self {
            name: profile.name.clone(),
            tint: profile.tint,
            inherit: profile.inherit,
            tuning: profile.tuning.as_ref().map(Into::into),
        }
    }
}

impl ThreadRecord {
    pub fn restore(self, id: Uuid) -> Thread {
        Thread {
            id,
            name: self.name,
            caller: self.caller,
            attached: self.attached,
            folders: self
                .folders
                .into_iter()
                .map(|FolderRecord { id, name }| Folder { id, name })
                .collect(),
        }
    }
}

impl From<&Thread> for ThreadRecord {
    fn from(thread: &Thread) -> Self {
        Self {
            name: thread.name.clone(),
            caller: thread.caller.clone(),
            attached: thread.attached.clone(),
            folders: thread
                .folders
                .iter()
                .map(|folder| FolderRecord {
                    id: folder.id,
                    name: folder.name.clone(),
                })
                .collect(),
        }
    }
}

impl HeadRecord {
    pub fn restore(self, id: Uuid) -> Head {
        Head {
            id,
            title: self.title,
            contexts: self.contexts,
            known: self
                .known
                .into_iter()
                .filter_map(KnownRecord::restore)
                .collect(),
            left: self.left,
            queue: self
                .queue
                .into_iter()
                .map(|QueuedRecord { text, topic }| Queued { text, topic })
                .collect(),
            attached: self.attached,
            hidden: self.hidden,
            warned: self.warned,
            folder: self.folder,
            origin: self.origin.map(|origin| Origin {
                session: origin.session,
                topic: origin.topic,
                passage: origin.passage,
                link: link(origin.agent, origin.by),
            }),
            trunk: self.trunk.map(|trunk| Trunk {
                session: trunk.session,
                title: trunk.title,
                turns: trunk.turns,
                mark: trunk.mark,
            }),
            after: self.after,
            load: self.load.map_or_else(Load::default, |load| Load {
                used: load.used,
                size: load.size,
                full: load.full,
            }),
            link: link(self.agent, self.by),
            seed: self.seed.map(|seed| Link {
                agent: seed.by,
                id: seed.agent,
            }),
            tuning: self.tuning.map(Into::into),
            updated: self.updated,
            excerpt: self
                .excerpt
                .map(|excerpt| (excerpt.voice.into(), excerpt.text)),
        }
    }
}

impl From<&Head> for HeadRecord {
    fn from(head: &Head) -> Self {
        Self {
            title: head.title.clone(),
            contexts: head.contexts.clone(),
            known: head.known.iter().map(KnownRecord::from).collect(),
            left: head.left.clone(),
            queue: head
                .queue
                .iter()
                .map(|queued| QueuedRecord {
                    text: queued.text.clone(),
                    topic: queued.topic,
                })
                .collect(),
            attached: head.attached.clone(),
            hidden: head.hidden.clone(),
            warned: head.warned,
            agent: head.link.as_ref().map(|link| link.id.clone()),
            by: by(head.link.as_ref()),
            seed: head.seed.as_ref().map(|link| SeedRecord {
                agent: link.id.clone(),
                by: link.agent.clone(),
            }),
            tuning: head.tuning.as_ref().map(Into::into),
            updated: head.updated,
            folder: head.folder,
            origin: head.origin.as_ref().map(|origin| OriginRecord {
                session: origin.session,
                topic: origin.topic,
                passage: origin.passage.clone(),
                agent: origin.link.as_ref().map(|link| link.id.clone()),
                by: by(origin.link.as_ref()),
            }),
            trunk: head.trunk.as_ref().map(|trunk| TrunkRecord {
                session: trunk.session,
                title: trunk.title.clone(),
                turns: trunk.turns,
                mark: trunk.mark.clone(),
            }),
            after: head.after,
            load: (head.load != Load::default()).then_some(LoadRecord {
                used: head.load.used,
                size: head.load.size,
                full: head.load.full,
            }),
            excerpt: head.excerpt.as_ref().map(|(voice, text)| ExcerptRecord {
                voice: (*voice).into(),
                text: text.clone(),
            }),
        }
    }
}

fn link(id: Option<String>, agent: String) -> Option<Link> {
    id.map(|id| Link { agent, id })
}

fn by(link: Option<&Link>) -> String {
    link.map_or_else(first, |link| link.agent.clone())
}

impl TurnRecord {
    pub fn restore(self, last: Option<Uuid>, own: Uuid) -> Turn {
        let voice = Voice::from(self.voice);
        let author = (voice == Voice::Agent).then(first);
        let follows = last.filter(|_| voice == Voice::Agent);
        let effort = self.effort.map(Into::into);
        Turn {
            topic: self.topic.or(follows).unwrap_or(own),
            voice,
            text: self.text,
            cuts: self.cuts,
            at: self.at,
            agent: self.agent.or(author),
            engine: self.model.map(|model| Engine { model, effort }),
            tools: self.tools.into_iter().map(Step::from).collect(),
            mark: self.mark,
        }
    }
}

impl From<&Turn> for TurnRecord {
    fn from(turn: &Turn) -> Self {
        Self {
            topic: Some(turn.topic),
            voice: turn.voice.into(),
            text: turn.text.clone(),
            cuts: turn.cuts.clone(),
            at: turn.at,
            agent: turn.agent.clone(),
            model: turn.engine.as_ref().map(|engine| engine.model.clone()),
            effort: turn
                .engine
                .as_ref()
                .and_then(|engine| engine.effort.map(Into::into)),
            tools: turn.tools.iter().filter_map(ToolRecord::of).collect(),
            mark: turn.mark.clone(),
        }
    }
}

impl From<VoiceRecord> for Voice {
    fn from(voice: VoiceRecord) -> Self {
        match voice {
            VoiceRecord::User => Self::User,
            VoiceRecord::Agent => Self::Agent,
        }
    }
}

impl From<Voice> for VoiceRecord {
    fn from(voice: Voice) -> Self {
        match voice {
            Voice::User => Self::User,
            Voice::Agent => Self::Agent,
        }
    }
}

#[derive(Deserialize, Serialize)]
struct TuningRecord {
    #[serde(default = "first")]
    agent: String,
    model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    effort: Option<EffortRecord>,
    mode: ModeRecord,
}

impl From<TuningRecord> for Tuning {
    fn from(record: TuningRecord) -> Self {
        Self {
            agent: record.agent,
            model: record.model,
            effort: record.effort.map(Into::into),
            mode: record.mode.into(),
        }
    }
}

impl From<&Tuning> for TuningRecord {
    fn from(tuning: &Tuning) -> Self {
        Self {
            agent: tuning.agent.clone(),
            model: tuning.model.clone(),
            effort: tuning.effort.map(Into::into),
            mode: tuning.mode.into(),
        }
    }
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum EffortRecord {
    Low,
    Medium,
    High,
    Extra,
    Max,
}

impl From<EffortRecord> for Effort {
    fn from(record: EffortRecord) -> Self {
        match record {
            EffortRecord::Low => Self::Low,
            EffortRecord::Medium => Self::Medium,
            EffortRecord::High => Self::High,
            EffortRecord::Extra => Self::Extra,
            EffortRecord::Max => Self::Max,
        }
    }
}

impl From<Effort> for EffortRecord {
    fn from(value: Effort) -> Self {
        match value {
            Effort::Low => Self::Low,
            Effort::Medium => Self::Medium,
            Effort::High => Self::High,
            Effort::Extra => Self::Extra,
            Effort::Max => Self::Max,
        }
    }
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum ModeRecord {
    Plan,
    Ask,
    Edit,
    Auto,
}

impl From<ModeRecord> for Mode {
    fn from(record: ModeRecord) -> Self {
        match record {
            ModeRecord::Plan => Self::Plan,
            ModeRecord::Ask => Self::Ask,
            ModeRecord::Edit => Self::Edit,
            ModeRecord::Auto => Self::Auto,
        }
    }
}

impl From<Mode> for ModeRecord {
    fn from(value: Mode) -> Self {
        match value {
            Mode::Plan => Self::Plan,
            Mode::Ask => Self::Ask,
            Mode::Edit => Self::Edit,
            Mode::Auto => Self::Auto,
        }
    }
}

#[derive(Deserialize, Serialize)]
struct KnownRecord {
    id: Uuid,
    mark: String,
}

impl KnownRecord {
    fn restore(self) -> Option<Known> {
        let mark = u64::from_str_radix(&self.mark, 16).ok()?;
        Some(Known { id: self.id, mark })
    }
}

impl From<&Known> for KnownRecord {
    fn from(known: &Known) -> Self {
        Self {
            id: known.id,
            mark: format!("{:016x}", known.mark),
        }
    }
}

#[derive(Deserialize, Serialize)]
pub struct ProposalRecord {
    name: String,
    session: Uuid,
    topic: Uuid,
    text: String,
}

impl ProposalRecord {
    pub fn of(context: &Context) -> Option<Self> {
        let proposal = context.proposal.as_ref()?;
        Some(Self {
            name: context.name.clone(),
            session: proposal.session,
            topic: proposal.topic,
            text: proposal.text.clone(),
        })
    }
}

pub fn context(id: Uuid, text: &str, record: Option<ProposalRecord>) -> Option<Context> {
    let (head, body) = text.split_once('\n').unwrap_or((text, ""));
    let written = head.strip_prefix("# ").map(|name| name.trim().to_owned());
    let proposed = record.as_ref().map(|record| record.name.clone());
    Some(Context {
        id,
        name: written.or(proposed)?,
        text: body.trim().to_owned(),
        proposal: record.map(|record| Proposal {
            text: record.text,
            session: record.session,
            topic: record.topic,
        }),
    })
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", content = "what", rename_all = "snake_case")]
enum ToolRecord {
    Read(String),
    Edit(String),
    Run(String),
    Search(String),
    Web(String),
    Connector { server: String, tool: String },
    Peers,
    Propose(String),
    Delegate(String),
    Other(String),
}

impl ToolRecord {
    fn of(step: &Step) -> Option<Self> {
        Some(match step.clone() {
            Step::Read(file) => Self::Read(file),
            Step::Edit(file) => Self::Edit(file),
            Step::Run(what) => Self::Run(what),
            Step::Search(what) => Self::Search(what),
            Step::Web(what) => Self::Web(what),
            Step::Connector { server, tool } => Self::Connector { server, tool },
            Step::Peers => Self::Peers,
            Step::Propose(name) => Self::Propose(name),
            Step::Delegate(what) => Self::Delegate(what),
            Step::Other(name) => Self::Other(name),
            Step::Write | Step::Plan => return None,
        })
    }
}

impl From<ToolRecord> for Step {
    fn from(record: ToolRecord) -> Self {
        match record {
            ToolRecord::Read(file) => Self::Read(file),
            ToolRecord::Edit(file) => Self::Edit(file),
            ToolRecord::Run(what) => Self::Run(what),
            ToolRecord::Search(what) => Self::Search(what),
            ToolRecord::Web(what) => Self::Web(what),
            ToolRecord::Connector { server, tool } => Self::Connector { server, tool },
            ToolRecord::Peers => Self::Peers,
            ToolRecord::Propose(name) => Self::Propose(name),
            ToolRecord::Delegate(what) => Self::Delegate(what),
            ToolRecord::Other(name) => Self::Other(name),
        }
    }
}
