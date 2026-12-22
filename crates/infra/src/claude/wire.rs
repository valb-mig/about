use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Line {
    StreamEvent {
        event: Stream,
        parent_tool_use_id: Option<String>,
    },
    Assistant {
        message: Message,
        parent_tool_use_id: Option<String>,
    },
    ControlRequest {
        request_id: String,
        request: Request,
    },
    Result {
        #[serde(default)]
        is_error: bool,
        #[serde(default)]
        result: String,
        #[serde(default)]
        errors: Vec<String>,
        #[serde(default)]
        terminal_reason: String,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Stream {
    ContentBlockStart {
        content_block: Block,
    },
    ContentBlockDelta {
        delta: Delta,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Delta {
    TextDelta {
        text: String,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize)]
pub struct Message {
    pub content: Vec<Block>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Block {
    Text {},
    ToolUse {
        name: String,
        input: Value,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "subtype", rename_all = "snake_case")]
pub enum Request {
    CanUseTool {
        tool_name: String,
        input: Value,
    },
    #[serde(other)]
    Other,
}

pub fn text(text: &str) -> Value {
    json!({
        "type": "user",
        "message": { "role": "user", "content": [{ "type": "text", "text": text }] },
    })
}

pub fn request(id: &str, subtype: &str) -> Value {
    json!({
        "type": "control_request",
        "request_id": id,
        "request": { "subtype": subtype },
    })
}

pub fn allow(id: &str, input: Value) -> Value {
    reply(id, json!({ "behavior": "allow", "updatedInput": input }))
}

pub fn deny(id: &str) -> Value {
    reply(
        id,
        json!({ "behavior": "deny", "message": "O usuário negou." }),
    )
}

fn reply(id: &str, response: Value) -> Value {
    json!({
        "type": "control_response",
        "response": { "subtype": "success", "request_id": id, "response": response },
    })
}
