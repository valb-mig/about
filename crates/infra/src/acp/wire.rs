use std::path::Path;

use serde_json::{Value, json};

const VERSION: u32 = 1;

pub fn initialize() -> Value {
    json!({
        "protocolVersion": VERSION,
        "clientCapabilities": {
            "fs": { "readTextFile": false, "writeTextFile": false },
            "terminal": false,
        },
        "clientInfo": { "name": "about", "version": env!("CARGO_PKG_VERSION") },
    })
}

pub fn opening(session: Option<&str>, folder: &Path, servers: &[Value]) -> Value {
    let mut params = json!({ "cwd": folder, "mcpServers": servers });
    if let Some(session) = session {
        params["sessionId"] = session.into();
    }
    params
}

pub fn prompt(session: &str, text: &str) -> Value {
    json!({ "sessionId": session, "prompt": [{ "type": "text", "text": text }] })
}

pub fn request(id: u64, method: &str, params: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
}

pub fn cancel(session: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "method": "session/cancel",
        "params": { "sessionId": session },
    })
}

pub fn result(id: &Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

pub fn unknown(id: &Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": -32601, "message": "Method not found" },
    })
}

pub fn picked(id: &Value, option: Option<&str>) -> Value {
    let outcome = match option {
        Some(option) => json!({ "outcome": "selected", "optionId": option }),
        None => json!({ "outcome": "cancelled" }),
    };
    result(id, json!({ "outcome": outcome }))
}

pub fn fault(error: &Value) -> String {
    let detail = [&error["data"]["message"], &error["data"], &error["message"]];
    let mut detail = detail.into_iter().filter_map(Value::as_str);
    detail.next().unwrap_or("erro sem explicação").to_owned()
}
