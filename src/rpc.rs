use serde_json::{json, Value};

use crate::{error::Error, handlers};

fn error(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// The `ConnectionParams` object sent as `params.params`.
fn connection(request: &Value) -> &Value {
    &request["params"]["params"]
}

fn reply(id: &Value, result: Result<Value, Error>) -> Value {
    match result {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err(failure) => error(id, -32000, &failure.to_string()),
    }
}

pub fn respond(line: &str) -> Option<Value> {
    let Ok(request) = serde_json::from_str::<Value>(line) else {
        return Some(error(&Value::Null, -32700, "Parse error"));
    };
    let id = &request["id"];
    let method = request["method"].as_str();
    if request["jsonrpc"] != "2.0"
        || method.is_none()
        || !(id.is_number() || id.is_string() || id.is_null())
    {
        return Some(error(&Value::Null, -32600, "Invalid request"));
    }
    request.get("id")?;
    Some(match method {
        Some("initialize" | "shutdown") => json!({"jsonrpc": "2.0", "id": id, "result": null}),
        Some("test_connection") => reply(
            id,
            handlers::connection::test_connection(connection(&request)),
        ),
        Some("ping") => reply(id, handlers::connection::ping(connection(&request))),
        _ => error(id, -32601, "Method not found"),
    })
}

#[cfg(test)]
mod tests;
