use std::path::Path;
use std::process::Stdio;

use about_core::drift::Drift;

use crate::os;

pub fn rooted(folder: &Path) -> bool {
    folder.join(".git").exists()
}

pub fn drift(folder: &Path) -> Option<Drift> {
    let output = os::command("git")
        .args(["--no-optional-locks", "-c", "core.fsmonitor=false", "-C"])
        .arg(folder)
        .args(["status", "--porcelain=v2", "--", "."])
        .stdin(Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    output.status.success().then(|| read(&text))
}

fn read(text: &str) -> Drift {
    let mut drift = Drift::default();
    for line in text.lines() {
        let mut parts = line.split(' ');
        let (kind, state) = (parts.next(), parts.next().unwrap_or_default());
        match kind {
            Some("?") => drift.added += 1,
            Some("1") if state.contains('D') => drift.removed += 1,
            Some("1") if state.contains('A') => drift.added += 1,
            Some("1" | "2" | "u") => drift.changed += 1,
            _ => {}
        }
    }
    drift
}
