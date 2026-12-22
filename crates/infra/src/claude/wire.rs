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
const SERVER: &str = "about";

const GUIDE: &str = "You are running inside about, an app where the user keeps several conversations in one thread. A \"contexto\" (context) is a named note of the thread, shared by its conversations. When the user asks to write, save, record or change something in a contexto, always call propose_context: saying you noted it saves nothing. Lines that start with [about] come from the app, not from the user.";

pub fn start() -> Value {
    json!({
        "type": "control_request",
        "request_id": "start",
        "request": { "subtype": "initialize", "sdkMcpServers": [SERVER] },
    })
}

pub fn greeting(version: &Value) -> Value {
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": SERVER, "version": env!("CARGO_PKG_VERSION") },
        "instructions": GUIDE,
    })
}

pub fn tools() -> Value {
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
