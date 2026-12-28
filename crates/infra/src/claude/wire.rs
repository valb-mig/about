use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Value, json};

use super::transcript::SYNTHETIC;
use crate::tools;

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Line {
    StreamEvent {
        event: Stream,
        parent_tool_use_id: Option<String>,
    },
    Assistant {
        #[serde(default)]
        uuid: String,
        message: Message,
        parent_tool_use_id: Option<String>,
    },
    System(System),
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
        #[serde(default, rename = "modelUsage")]
        models: HashMap<String, Model>,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "subtype", rename_all = "snake_case")]
pub enum System {
    Init,
    TaskStarted {
        task_id: String,
        #[serde(default)]
        tool_use_id: String,
        #[serde(default)]
        description: String,
        #[serde(default)]
        task_type: String,
        #[serde(default)]
        is_backgrounded: bool,
    },
    TaskNotification {
        task_id: String,
        #[serde(default)]
        status: String,
        #[serde(default)]
        summary: String,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Stream {
    MessageStart {
        message: Opening,
    },
    MessageDelta {
        #[serde(default)]
        usage: Usage,
    },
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
#[serde(rename_all = "camelCase")]
pub struct Model {
    #[serde(default)]
    pub context_window: u64,
}

#[derive(Debug, Deserialize)]
pub struct Opening {
    #[serde(default)]
    pub model: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Usage {
    input_tokens: u64,
    cache_creation_input_tokens: u64,
    cache_read_input_tokens: u64,
    output_tokens: u64,
}

impl Usage {
    pub fn total(&self) -> u64 {
        self.input_tokens
            + self.cache_creation_input_tokens
            + self.cache_read_input_tokens
            + self.output_tokens
    }
}

#[derive(Debug, Deserialize)]
pub struct Message {
    #[serde(default)]
    pub model: String,
    pub content: Vec<Block>,
}

impl Message {
    pub fn speaks(&self) -> bool {
        let said = |block: &Block| matches!(block, Block::Text { text } if !text.trim().is_empty());
        self.model != SYNTHETIC && self.content.iter().any(said)
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Block {
    Text {
        #[serde(default)]
        text: String,
    },
    Image {},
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
        agent_id: Option<String>,
    },
    McpMessage {
        message: Value,
    },
    #[serde(other)]
    Other,
}

pub const PEERS: &str = "mcp__about__sessions";
pub const PROPOSE: &str = "mcp__about__propose_context";
pub fn start() -> Value {
    json!({
        "type": "control_request",
        "request_id": "start",
        "request": { "subtype": "initialize", "sdkMcpServers": [tools::NAME] },
    })
}

pub fn result(id: &str, rpc: &Value, result: Value) -> Value {
    let message = json!({ "jsonrpc": "2.0", "id": rpc, "result": result });
    reply(id, json!({ "mcp_response": message }))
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

pub fn end(errand: &str) -> Value {
    json!({
        "type": "control_request",
        "request_id": format!("end-{errand}"),
        "request": { "subtype": "stop_task", "task_id": errand },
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
