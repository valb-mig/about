use about_core::agent::{Brief, Mode};
use serde_json::{Map, Value, json};

const FREE: [&str; 6] = ["todowrite", "todoread", "skill", "task", "lsp", "question"];
const LOOKING: [&str; 4] = ["read", "glob", "grep", "list"];

pub fn permission(brief: &Brief) -> Value {
    let mut rules = Map::new();
    rules.insert("*".to_owned(), "ask".into());
    rules.insert("about_*".to_owned(), "allow".into());
    for tool in FREE {
        rules.insert(tool.to_owned(), "allow".into());
    }
    for tool in LOOKING {
        let rule = if brief.guarded { "ask" } else { "allow" };
        rules.insert(tool.to_owned(), rule.into());
    }
    if !brief.guarded {
        let secret = json!({ "*": "allow", "*.env": "ask", "*.env.*": "ask" });
        rules.insert("read".to_owned(), secret);
    }
    let edit = match brief.tuning.mode {
        Mode::Plan => "deny",
        Mode::Edit => "allow",
        Mode::Ask | Mode::Auto => "ask",
    };
    rules.insert("edit".to_owned(), edit.into());
    let mut outside = Map::new();
    outside.insert("*".to_owned(), "ask".into());
    for path in brief.reach.iter().filter(|path| path.is_dir()) {
        outside.insert(format!("{}/*", path.display()), "allow".into());
    }
    rules.insert("external_directory".to_owned(), outside.into());
    Value::Object(rules)
}
