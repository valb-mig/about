use std::env;
use std::path::PathBuf;
use std::process::Command;

use about_core::agent::{Brief, Effort, Mode, Start};
use serde_json::json;

use super::wire;

pub const PROGRAM: &str = "claude";

const HIDDEN: &str = "AskUserQuestion,ListAgents";

pub fn build(brief: &Brief) -> Command {
    let mut command = Command::new(program());
    command
        .current_dir(&brief.folder)
        .args(["-p", "--verbose", "--include-partial-messages"])
        .args(["--input-format", "stream-json"])
        .args(["--output-format", "stream-json"])
        .args(["--permission-prompt-tool", "stdio"])
        .args(["--disallowedTools", HIDDEN])
        .args(["--allowedTools", &[wire::PEERS, wire::PROPOSE].join(",")])
        .args(["--model", &brief.tuning.model])
        .args(["--permission-mode", mode(brief.tuning.mode)])
        .args(start(brief));
    if !brief.inherit {
        command.env("CLAUDE_CODE_DISABLE_AUTO_MEMORY", "1");
        command.args(["--setting-sources", "", "--strict-mcp-config"]);
    }
    if !brief.manner.trim().is_empty() {
        command.args(["--append-system-prompt", &brief.manner]);
    }
    for path in &brief.reach {
        command.arg("--add-dir").arg(path);
    }
    if let Some(level) = brief.tuning.effort {
        command.args(["--effort", effort(level)]);
    }
    if brief.guarded {
        let rules = json!({ "permissions": { "ask": ["Read", "Grep", "Glob", "Bash"] } });
        command.args(["--settings", &rules.to_string()]);
    }
    command
}

fn start(brief: &Brief) -> Vec<String> {
    let own = brief.session.to_string();
    match brief.start {
        Start::New => vec!["--session-id".into(), own],
        Start::Resume => vec!["--resume".into(), own],
        Start::Fork(from) => vec![
            "--resume".into(),
            from.to_string(),
            "--fork-session".into(),
            "--session-id".into(),
            own,
        ],
    }
}

fn program() -> PathBuf {
    let local = env::home_dir()
        .unwrap_or_default()
        .join(".local/bin")
        .join(PROGRAM);
    if local.exists() {
        local
    } else {
        PROGRAM.into()
    }
}

fn effort(level: Effort) -> &'static str {
    match level {
        Effort::Low => "low",
        Effort::Medium => "medium",
        Effort::High => "high",
        Effort::Extra => "xhigh",
        Effort::Max => "max",
    }
}

fn mode(mode: Mode) -> &'static str {
    match mode {
        Mode::Plan => "plan",
        Mode::Ask => "manual",
        Mode::Edit => "acceptEdits",
        Mode::Auto => "auto",
    }
}
