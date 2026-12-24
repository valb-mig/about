use std::path::Path;
use std::process::{Command, Stdio};

use about_core::agent::{Brief, Effort, Mode};
use serde_json::Value;

use super::rules;
use crate::os;

const APART: [&str; 3] = [
    "OPENCODE_DISABLE_CLAUDE_CODE",
    "OPENCODE_DISABLE_EXTERNAL_SKILLS",
    "OPENCODE_DISABLE_PROJECT_CONFIG",
];

pub fn build(program: &Path, brief: &Brief) -> Command {
    let mut command = os::command(program);
    command
        .current_dir(&brief.folder)
        .args(["acp", "--print-logs", "--log-level", "ERROR"])
        .env("OPENCODE_PERMISSION", rules::permission(brief).to_string());
    if !brief.inherit {
        command.arg("--pure").envs(APART.map(|name| (name, "1")));
    }
    command
}

pub fn models(program: &Path, folder: &Path) -> Option<Vec<String>> {
    let mut command = os::command(program);
    command.arg("models").current_dir(folder);
    let quiet = command.stdin(Stdio::null()).stderr(Stdio::null());
    let said = String::from_utf8(quiet.output().ok()?.stdout).ok()?;
    let lines = said.lines().map(str::trim);
    let models = lines.filter(|line| line.contains('/') && !line.contains(' '));
    Some(models.map(str::to_owned).collect::<Vec<_>>()).filter(|models| !models.is_empty())
}

pub fn variant(level: Effort) -> &'static str {
    match level {
        Effort::Low => "low",
        Effort::Medium => "medium",
        Effort::High => "high",
        Effort::Extra => "xhigh",
        Effort::Max => "max",
    }
}

pub fn mode(mode: Mode) -> &'static str {
    match mode {
        Mode::Plan => "plan",
        Mode::Ask | Mode::Edit | Mode::Auto => "build",
    }
}

pub fn complaint(line: &str) -> Option<String> {
    if !line.starts_with("ERROR") || line.contains(" small=true ") {
        return None;
    }
    if line.contains(" service=session.processor ") {
        let (_, error) = line.split_once(" error=")?;
        let error = error.split(" stack=").next()?.trim();
        return Some(error.to_owned()).filter(|error| !error.is_empty());
    }
    let (_, error) = line.split_once(" error={")?;
    let error = format!("{{{error}");
    let mut found = serde_json::Deserializer::from_str(&error).into_iter::<Value>();
    let error = &found.next()?.ok()?["error"];
    let last = error["errors"].as_array().and_then(|errors| errors.last());
    reason(last.unwrap_or(error)).or_else(|| reason(error))
}

fn reason(error: &Value) -> Option<String> {
    let places = [
        "/data/error/message",
        "/data/message",
        "/message",
        "/statusCode",
    ];
    places.iter().find_map(|place| match error.pointer(place)? {
        Value::String(message) => Some(message.clone()),
        Value::Number(code) => Some(format!("o provedor respondeu com erro {code}")),
        _ => None,
    })
}
