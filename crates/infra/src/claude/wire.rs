use serde::Deserialize;
use serde_json::{Value, json};

use crate::tools;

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
