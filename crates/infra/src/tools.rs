use about_core::agent::Tool;
use serde_json::{Value, json};

pub const NAME: &str = "about";

pub const GUIDE: &str = "You are running inside about, an app where the user keeps several conversations in one thread. A \"contexto\" (context) is a named note of the thread, shared by its conversations. When the user asks to write, save, record or change something in a contexto, always call propose_context: saying you noted it saves nothing. Lines that start with [about] come from the app, not from the user.";

pub enum Served {
    Result(Value),
    Call(Tool),
}

pub fn serve(message: &Value) -> Served {
    let params = &message["params"];
    Served::Result(match message["method"].as_str() {
        Some("initialize") => greeting(&params["protocolVersion"]),
        Some("tools/list") => tools(),
        Some("tools/call") => {
            let text = |key: &str| params["arguments"][key].as_str().unwrap_or_default();
            return Served::Call(match params["name"].as_str() {
                Some("propose_context") => Tool::Propose {
                    name: text("name").to_owned(),
                    text: text("text").to_owned(),
                },
                _ => Tool::Peers,
            });
        }
        _ => json!({}),
    })
}

fn greeting(version: &Value) -> Value {
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": NAME, "version": env!("CARGO_PKG_VERSION") },
        "instructions": GUIDE,
    })
}

fn tools() -> Value {
    json!({ "tools": [{
        "name": "sessions",
        "description": "Lists the other conversations of this thread, which other agents may be working on right now, in the same files: title, state and last message. Call it before changing files that another conversation may be touching, or when the user mentions something decided elsewhere.",
        "inputSchema": { "type": "object", "properties": {} },
    }, {
        "name": "propose_context",
        "description": "Writes or rewrites one context of this thread: a short Markdown note about a single subject, which the user can turn on in other conversations. Send the whole new text, not a patch, without a title. The user has to approve it before anything changes. Use it when the user asks to save, record or change something in a context. Use an existing name to change that context.",
        "inputSchema": {
            "type": "object",
            "properties": { "name": { "type": "string" }, "text": { "type": "string" } },
            "required": ["name", "text"],
        },
    }] })
}

pub fn said(text: &str) -> Value {
    json!({ "content": [{ "type": "text", "text": text }] })
}
