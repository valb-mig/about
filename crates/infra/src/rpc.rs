use serde_json::{Value, json};

const MISSING: i32 = -32601;

pub fn result(id: &Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

pub fn error(id: &Value, code: i32, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

pub fn unknown(id: &Value) -> Value {
    error(id, MISSING, "Method not found")
}
