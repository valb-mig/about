use about_core::post::{Echo, Post, Target};
use about_core::store::Place;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize, Serialize)]
#[serde(untagged)]
pub enum LetterRecord {
    Quit { quit: bool },
    Post(PostRecord),
}

#[derive(Deserialize, Serialize)]
pub struct PostRecord {
    to: TargetRecord,
    text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    model: Option<String>,
    #[serde(default)]
    fresh: bool,
    #[serde(default)]
    wait: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum TargetRecord {
    Session(PlaceRecord, Uuid),
    Thread(PlaceRecord),
    Caller(String),
}

#[derive(Deserialize, Serialize)]
struct PlaceRecord {
    profile: Uuid,
    thread: Uuid,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EchoRecord {
    Sent(SentRecord),
    Asking,
    Answer(String),
    Lost(String),
}

#[derive(Deserialize, Serialize)]
pub struct SentRecord {
    place: PlaceRecord,
    session: Uuid,
}

impl From<Place> for PlaceRecord {
    fn from(Place { profile, thread }: Place) -> Self {
        Self { profile, thread }
    }
}

impl From<PlaceRecord> for Place {
    fn from(PlaceRecord { profile, thread }: PlaceRecord) -> Self {
        Self { profile, thread }
    }
}

impl From<&Post> for PostRecord {
    fn from(post: &Post) -> Self {
        Self {
            to: match &post.to {
                Target::Session(place, id) => TargetRecord::Session((*place).into(), *id),
                Target::Thread(place) => TargetRecord::Thread((*place).into()),
                Target::Caller(name) => TargetRecord::Caller(name.clone()),
            },
            text: post.text.clone(),
            agent: post.agent.clone(),
            model: post.model.clone(),
            fresh: post.fresh,
            wait: post.wait,
        }
    }
}

impl From<PostRecord> for Post {
    fn from(record: PostRecord) -> Self {
        Self {
            to: match record.to {
                TargetRecord::Session(place, id) => Target::Session(place.into(), id),
                TargetRecord::Thread(place) => Target::Thread(place.into()),
                TargetRecord::Caller(name) => Target::Caller(name),
            },
            text: record.text,
            agent: record.agent,
            model: record.model,
            fresh: record.fresh,
            wait: record.wait,
        }
    }
}

impl From<Echo> for EchoRecord {
    fn from(echo: Echo) -> Self {
        match echo {
            Echo::Sent(place, session) => Self::Sent(SentRecord {
                place: place.into(),
                session,
            }),
            Echo::Asking => Self::Asking,
            Echo::Answer(text) => Self::Answer(text),
            Echo::Lost(why) => Self::Lost(why),
        }
    }
}

impl From<EchoRecord> for Echo {
    fn from(record: EchoRecord) -> Self {
        match record {
            EchoRecord::Sent(sent) => Self::Sent(sent.place.into(), sent.session),
            EchoRecord::Asking => Self::Asking,
            EchoRecord::Answer(text) => Self::Answer(text),
            EchoRecord::Lost(why) => Self::Lost(why),
        }
    }
}
