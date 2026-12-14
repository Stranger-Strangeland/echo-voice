// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/mcp/socket.rs
//! The local socket server for MCP and the bridge's client connection to it.

use std::io::{BufRead, BufReader, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use interprocess::local_socket::{prelude::*, ListenerOptions, Stream};

use crate::mcp::protocol::{handle_line, McpSession, ToolHost};
use crate::mcp::token::tokens_match;
use crate::util::paths::DataPaths;

/// The socket's name: on Unix the path of `paths.socket_file`; on Windows "echo-voice-mcp-" and the user name.
pub fn socket_name(paths: &DataPaths) -> String {
    #[cfg(unix)]
    {
        paths.socket_file.to_string_lossy().into_owned()
    }
    #[cfg(windows)]
    {
        let user = std::env::var("USERNAME").unwrap_or_default();
        format!("echo-voice-mcp-{}", user)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = paths;
        String::new()
    }
}

/// Turns the name into the crate's name type for this system.
// Checked against interprocess 2.4.11 name/to_name.rs: `PathBuf::to_fs_name::<GenericFilePath>()` (owned, so the name is 'static) and `to_ns_name::<GenericNamespaced>()`. The Windows branch was checked by reading only; it cannot compile here.
fn to_local_name(name: &str) -> Result<interprocess::local_socket::Name<'static>, String> {
    #[cfg(unix)]
    {
        use interprocess::local_socket::GenericFilePath;
        std::path::PathBuf::from(name)
            .to_fs_name::<GenericFilePath>()
            .map_err(|e| format!("The socket name could not be used: {}.", e))
    }
    #[cfg(windows)]
    {
        use interprocess::local_socket::GenericNamespaced;
        name.to_ns_name::<GenericNamespaced>()
            .map_err(|e| format!("The socket name could not be used: {}.", e))
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = name;
        Err("Local sockets are not supported on this system.".to_string())
    }
}

/// Starts the socket server on its own thread: the handshake, then JSON-RPC lines both ways.
pub fn start_socket_server(
    host: Arc<dyn ToolHost>,
    token: String,
    name: String,
    stop: Arc<AtomicBool>,
) -> Result<std::thread::JoinHandle<()>, String> {
    #[cfg(unix)]
    {
        // A stale socket file from an earlier run would stop the listener.
        let _ = std::fs::remove_file(&name);
    }
    let local = to_local_name(&name)?;
    // Checked against interprocess 2.4.11 listener/options.rs: `ListenerOptions::new().name(..).create_sync()`.
    let listener = ListenerOptions::new()
        .name(local)
        .create_sync()
        .map_err(|e| format!("The MCP socket could not be opened: {}.", e))?;
    #[cfg(unix)]
    {
        // CHOICE: the socket file is made readable by this user only. The crate's own `mode` option is unsupported on macOS, so chmod the path after the bind.
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&name, std::fs::Permissions::from_mode(0o600));
    }
    std::thread::Builder::new()
        .name("mcp-socket".to_string())
        .spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                // Checked against interprocess 2.4.11 listener/trait.rs: `accept()` blocks and gives a Stream.
                let conn = match listener.accept() {
                    Ok(conn) => conn,
                    Err(_) => {
                        std::thread::sleep(std::time::Duration::from_millis(100));
                        continue;
                    }
                };
                if stop.load(Ordering::Relaxed) {
                    drop(conn);
                    break;
                }
                let host = Arc::clone(&host);
                let token = token.clone();
                std::thread::spawn(move || {
                    serve_connection(conn, host, token);
                });
            }
            #[cfg(unix)]
            {
                let _ = std::fs::remove_file(&name);
            }
        })
        .map_err(|e| format!("The MCP socket thread could not start: {}.", e))
}

/// One connection: the handshake, then one `McpSession` over the lines.
fn serve_connection(
    conn: Stream,
    host: Arc<dyn ToolHost>,
    token: String,
) {
    // `&Stream` implements Read and Write (stream/enum.rs), so reading and writing share one stream.
    let mut writer = &conn;
    let mut reader = BufReader::new(&conn);
    let mut first = String::new();
    if reader.read_line(&mut first).is_err() || first.trim().is_empty() {
        return;
    }
    let hello: serde_json::Value = match serde_json::from_str(first.trim()) {
        Ok(value) => value,
        Err(_) => serde_json::Value::Null,
    };
    let given = hello.get("token").and_then(|t| t.as_str()).unwrap_or("");
    let client = hello
        .get("client")
        .and_then(|c| c.as_str())
        .unwrap_or("unknown client")
        .to_string();
    if !tokens_match(given, &token) {
        let reply = serde_json::json!({ "ok": false, "error": "The token was refused." });
        let _ = writeln!(writer, "{}", reply);
        let _ = writer.flush();
        return;
    }
    let _ = writeln!(writer, "{}", serde_json::json!({ "ok": true }));
    let _ = writer.flush();
    let mut session = McpSession::new();
    session.client = client;
    let mut line = String::new();
    while reader.read_line(&mut line).is_ok() {
        if line.trim().is_empty() {
            line.clear();
            continue;
        }
        if let Some(reply) = handle_line(host.as_ref(), &mut session, line.trim_end()) {
            if writeln!(writer, "{}", reply).is_err() || writer.flush().is_err() {
                break;
            }
        }
        line.clear();
    }
}

/// Wakes the socket server with one connection to itself, so a blocked accept returns.
pub fn wake_socket_server(name: &str) {
    if let Ok(local) = to_local_name(name) {
        let _ = Stream::connect(local);
    }
}

/// Connects as the bridge client and does the handshake; the offline sentence when it cannot.
pub fn connect_bridge(name: &str, token: &str) -> Result<Stream, String> {
    let local = to_local_name(name)?;
    // Checked against interprocess 2.4.11 stream/trait.rs: `Stream::connect(Name)`.
    let mut stream = Stream::connect(local)
        .map_err(|_| "Echo Voice is not running, or MCP is off in its Settings.".to_string())?;
    let hello = serde_json::json!({ "token": token, "client": "echo-voice-mcp" });
    writeln!(stream, "{}", hello)
        .map_err(|_| "Echo Voice is not running, or MCP is off in its Settings.".to_string())?;
    stream
        .flush()
        .map_err(|_| "Echo Voice is not running, or MCP is off in its Settings.".to_string())?;
    let mut reply = String::new();
    // One reply line is read through a buffer on `&stream`; the buffer holds at most that line, because the app sends nothing more until a request comes.
    BufReader::new(&stream)
        .read_line(&mut reply)
        .map_err(|_| "Echo Voice is not running, or MCP is off in its Settings.".to_string())?;
    let value: serde_json::Value = serde_json::from_str(reply.trim())
        .map_err(|_| "Echo Voice is not running, or MCP is off in its Settings.".to_string())?;
    if value.get("ok").and_then(|o| o.as_bool()) != Some(true) {
        return Err("Echo Voice is not running, or MCP is off in its Settings.".to_string());
    }
    Ok(stream)
}
