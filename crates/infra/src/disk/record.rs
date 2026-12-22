use std::path::PathBuf;

use about_core::agent::{Effort, Mode, Tuning};
use about_core::profile::Profile;
use about_core::session::{Head, Turn, Voice};
use about_core::thread::{Folder, Thread};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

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
    #[serde(skip_serializing_if = "Option::is_none")]
    agent: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    folder: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tuning: Option<TuningRecord>,
    #[serde(skip_serializing_if = "Option::is_none")]
    excerpt: Option<ExcerptRecord>,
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
    #[serde(default)]
    at: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    agent: Option<String>,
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
            attached: self.attached,
            folder: self.folder,
            agent: self.agent,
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
            attached: head.attached.clone(),
            agent: head.agent,
            tuning: head.tuning.as_ref().map(Into::into),
            updated: head.updated,
            folder: head.folder,
            excerpt: head.excerpt.as_ref().map(|(voice, text)| ExcerptRecord {
                voice: (*voice).into(),
                text: text.clone(),
            }),
        }
    }
}

impl TurnRecord {
    pub fn restore(self, last: Option<Uuid>, own: Uuid) -> Turn {
        let voice = Voice::from(self.voice);
        let follows = last.filter(|_| voice == Voice::Agent);
        Turn {
            topic: self.topic.or(follows).unwrap_or(own),
            voice,
            text: self.text,
            at: self.at,
            agent: self.agent,
        }
    }
}

impl From<&Turn> for TurnRecord {
    fn from(turn: &Turn) -> Self {
        Self {
            topic: Some(turn.topic),
            voice: turn.voice.into(),
            text: turn.text.clone(),
            at: turn.at,
            agent: turn.agent.clone(),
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
    model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    effort: Option<EffortRecord>,
    mode: ModeRecord,
}

impl From<TuningRecord> for Tuning {
    fn from(record: TuningRecord) -> Self {
        Self {
            model: record.model,
            effort: record.effort.map(Into::into),
            mode: record.mode.into(),
        }
    }
}

impl From<&Tuning> for TuningRecord {
    fn from(tuning: &Tuning) -> Self {
        Self {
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
