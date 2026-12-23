use about_core::session::{Head, Turn, Voice};
use serde_json::{Value, json};

use super::roster::Row;

pub fn threads(rows: &[Row]) -> Value {
    let rows = rows.iter().map(|row| {
        json!({
            "thread": row.code,
            "name": row.thread.name,
            "profile": row.profile.name,
            "attached": row.thread.attached,
            "sessions": row.heads.len(),
            "updated": row.updated(),
        })
    });
    rows.collect()
}

pub fn sessions(thread: usize, heads: &[(usize, Head)]) -> Value {
    let rows = heads.iter().map(|(code, head)| {
        let last = head.excerpt.as_ref();
        let last = last.map(|(voice, text)| json!({ "voice": self::voice(*voice), "text": text }));
        json!({
            "thread": thread,
            "session": code,
            "title": head.title,
            "branch": head.origin.is_some(),
            "updated": head.updated,
            "last": last,
        })
    });
    rows.collect()
}

pub fn talk(thread: usize, session: usize, head: &Head, turns: &[Turn]) -> Value {
    let turns = turns.iter().map(|turn| {
        json!({
            "topic": turn.topic.to_string(),
            "voice": voice(turn.voice),
            "agent": turn.agent,
            "text": turn.text,
            "at": turn.at,
        })
    });
    json!({
        "thread": thread,
        "session": session,
        "title": head.title,
        "turns": turns.collect::<Vec<_>>(),
    })
}

pub fn sent(codes: Option<(usize, usize)>, reply: Option<&str>) -> Value {
    let (thread, session) = codes.unzip();
    let mut sent = json!({ "thread": thread, "session": session });
    if let Some(reply) = reply {
        sent["reply"] = reply.into();
    }
    sent
}

fn voice(voice: Voice) -> &'static str {
    match voice {
        Voice::User => "user",
        Voice::Agent => "agent",
    }
}
