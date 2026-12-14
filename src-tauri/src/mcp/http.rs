// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/mcp/http.rs
//! The MCP HTTP address: a tiny_http server on 127.0.0.1 that answers JSON-RPC over POST with token, origin and session checks.

use crate::mcp::http_check;
use crate::mcp::protocol::{handle_message, McpSession, ToolHost};
use crate::mcp::rpc;
use crate::mcp::token;
use std::collections::HashMap;
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

/// The only port the HTTP address listens on.
pub const MCP_PORT: u16 = 47833;

/// A running HTTP server: the shared listener and the thread that accepts requests.
pub struct HttpRunning {
    /// The shared tiny_http server, used to wake the accept loop on stop.
    pub server: Arc<tiny_http::Server>,
    /// The thread that accepts requests and hands each one to its own worker thread.
    pub thread: std::thread::JoinHandle<()>,
}

/// The sessions of the HTTP address, keyed by the `Mcp-Session-Id` this server gave out.
type Sessions = Mutex<HashMap<String, McpSession>>;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Starts the HTTP server on 127.0.0.1 only, with each request handled on its own thread.
pub fn start_http_server(host: Arc<dyn ToolHost>, token: String) -> Result<HttpRunning, String> {
    let address = format!("127.0.0.1:{}", MCP_PORT);
    let server = tiny_http::Server::http(&address)
        .map_err(|_| "Port 47833 is in use. Close the other program using it, then try again.".to_string())?;
    let server = Arc::new(server);
    let sessions: Arc<Sessions> = Arc::new(Mutex::new(HashMap::new()));
    let stop = Arc::new(AtomicBool::new(false));
    let accept_server = Arc::clone(&server);
    let accept_stop = Arc::clone(&stop);
    let thread = std::thread::spawn(move || {
        while !accept_stop.load(Ordering::SeqCst) {
            // Checked against tiny_http 0.12.0 source: after unblock, recv returns an error and the loop ends.
            match accept_server.recv() {
                Ok(request) => {
                    let host = Arc::clone(&host);
                    let token = token.clone();
                    let sessions = Arc::clone(&sessions);
                    std::thread::spawn(move || {
                        answer(host, &token, &sessions, request);
                    });
                }
                Err(_) => break,
            }
        }
    });
    Ok(HttpRunning { server, thread })
}

/// Stops the server: wakes the blocked accept call, then waits for its thread.
pub fn stop_http_server(running: HttpRunning) {
    running.server.unblock();
    let _ = running.thread.join();
}

// CHOICE: header lookup by name, case ignored, written here because tiny_http's
// HeaderField comparison by name is not certain.
fn header_value(request: &tiny_http::Request, name: &str) -> Option<String> {
    request
        .headers()
        .iter()
        .find(|field| field.field.as_str().as_str().eq_ignore_ascii_case(name))
        .map(|field| field.value.as_str().to_string())
}

fn read_body(request: &mut tiny_http::Request) -> String {
    let mut text = String::new();
    // CHOICE: a 1 MB body limit, far above any JSON-RPC message this server expects.
    let _ = request.as_reader().take(1_048_576).read_to_string(&mut text);
    text
}

fn json_response(request: tiny_http::Request, code: u16, body: String, session_id: Option<&str>) {
    // Checked against tiny_http 0.12.0 source.
    let content_type = tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).ok();
    let mut response = tiny_http::Response::from_string(body).with_status_code(code);
    if let Some(header) = content_type {
        response = response.with_header(header);
    }
    if let Some(id) = session_id {
        // Checked against tiny_http 0.12.0 source.
        if let Ok(header) = tiny_http::Header::from_bytes(&b"Mcp-Session-Id"[..], id.as_bytes()) {
            response = response.with_header(header);
        }
    }
    let _ = request.respond(response);
}

fn empty_response(request: tiny_http::Request, code: u16) {
    // Checked against tiny_http 0.12.0 source.
    let _ = request.respond(tiny_http::Response::empty(code));
}

fn method_name(method: &tiny_http::Method) -> &'static str {
    match method {
        tiny_http::Method::Get => "GET",
        tiny_http::Method::Post => "POST",
        // Checked against tiny_http 0.12.0 source.
        tiny_http::Method::Delete => "DELETE",
        _ => "OTHER",
    }
}

fn answer(host: Arc<dyn ToolHost>, token: &str, sessions: &Sessions, mut request: tiny_http::Request) {
    let method = method_name(request.method());
    let authorization = header_value(&request, "Authorization");
    let origin = header_value(&request, "Origin");
    let session_id = header_value(&request, "Mcp-Session-Id");
    let body = read_body(&mut request);

    if let Some(code) = http_check::status_for_method(method) {
        empty_response(request, code);
        return;
    }

    if method == "DELETE" {
        // DELETE with the session id ends the session.
        match session_id.as_deref() {
            Some(id) => {
                lock(sessions).remove(id);
                empty_response(request, 200);
            }
            None => empty_response(request, 400),
        }
        return;
    }

    let message = match rpc::parse_text(&body) {
        Ok(message) => message,
        Err(error) => {
            // CHOICE: a body that is not JSON answers 400 with the -32700 error response.
            json_response(request, 400, error.to_string(), None);
            return;
        }
    };

    let is_initialize = message.get("method").and_then(|value| value.as_str()) == Some("initialize");
    let held: Vec<String> = lock(sessions).keys().cloned().collect();
    if let Err(code) = http_check::check_post(
        authorization.as_deref(),
        origin.as_deref(),
        session_id.as_deref(),
        token,
        &held,
        is_initialize,
    ) {
        empty_response(request, code);
        return;
    }

    let request_value = match rpc::to_request(&message) {
        Ok(request_value) => request_value,
        Err(error) => {
            // CHOICE: a batch or a message with no method answers 400 with the -32600 error response.
            json_response(request, 400, error.to_string(), None);
            return;
        }
    };
    let _ = request_value;

    let mut session = if is_initialize {
        McpSession::new()
    } else {
        match lock(sessions).get(session_id.as_deref().unwrap_or("")).cloned() {
            Some(session) => session,
            None => {
                empty_response(request, 400);
                return;
            }
        }
    };

    let reply = handle_message(host.as_ref(), &mut session, &message);

    match reply {
        None => {
            // A notification: 202 with no body. An initialise notification still opens a session.
            if is_initialize {
                if let Ok(id) = token::random_hex(16) {
                    lock(sessions).insert(id, session);
                }
            }
            empty_response(request, 202);
        }
        Some(value) => {
            let mut given: Option<String> = None;
            if is_initialize {
                if let Ok(id) = token::random_hex(16) {
                    lock(sessions).insert(id.clone(), session);
                    given = Some(id);
                }
            } else if let Some(id) = session_id.as_deref() {
                lock(sessions).insert(id.to_string(), session);
            }
            json_response(request, 200, value.to_string(), given.as_deref());
        }
    }
}

// NOTE: the reply value is written with serde_json's compact to_string; the transport asks for
// application/json but does not fix the spacing, so no indented form is used here.
// NOTE: the `stop` flag is created and held but never set by this file; the app stops the
// server through `stop_http_server` (its unblock call), so the flag is a spare for callers.
