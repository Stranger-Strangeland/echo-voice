// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/mcp/rpc.rs
//! Parses JSON-RPC 2.0 messages and builds result or error responses for MCP.

use serde_json::{json, Value};

/// A parsed JSON-RPC 2.0 request or notification.
#[derive(Debug, Clone, PartialEq)]
pub struct RpcRequest {
    /// Request identifier, or `None` for a notification.
    pub id: Option<serde_json::Value>,
    /// Name of the method to invoke.
    pub method: String,
    /// Method parameters, or `Value::Null` when absent.
    pub params: serde_json::Value,
}

/// Parses a JSON-RPC 2.0 text line into a JSON value, returning a `-32700` error response on invalid JSON.
pub fn parse_text(text: &str) -> Result<serde_json::Value, serde_json::Value> {
    serde_json::from_str::<Value>(text)
        .map_err(|_| error_response(&Value::Null, -32700, "Parse error."))
}

/// Converts a JSON value into an `RpcRequest`, returning a `-32600` error response for batches or invalid requests.
pub fn to_request(message: &serde_json::Value) -> Result<RpcRequest, serde_json::Value> {
    if message.is_array() {
        return Err(error_response(&Value::Null, -32600, "Batches are not supported."));
    }
    let Some(obj) = message.as_object() else {
        return Err(error_response(&Value::Null, -32600, "Invalid request."));
    };
    let Some(method) = obj.get("method").and_then(Value::as_str) else {
        let err_id = obj.get("id").unwrap_or(&Value::Null);
        return Err(error_response(err_id, -32600, "Invalid request."));
    };
    // CHOICE: Keep an explicit null `id` as `Some(Value::Null)` and treat only an omitted `id` as a notification (`None`).
    let id = obj.get("id").cloned();
    let params = obj.get("params").cloned().unwrap_or(Value::Null);
    Ok(RpcRequest {
        id,
        method: method.to_string(),
        params,
    })
}

/// Builds a JSON-RPC 2.0 success response for the given request identifier and result payload.
pub fn result_response(id: &serde_json::Value, result: serde_json::Value) -> serde_json::Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result,
    })
}

/// Builds a JSON-RPC 2.0 error response for the given request identifier, error code and message.
pub fn error_response(id: &serde_json::Value, code: i64, message: &str) -> serde_json::Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message,
        },
    })
}
