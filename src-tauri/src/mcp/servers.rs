// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/mcp/servers.rs
//! Starts and stops the local MCP socket server and the optional HTTP server so that they match the settings in force.
// NOTE: `AppState.mcp_running` is `Mutex<Option<McpRunning>>` and `AppState.paths` is a `DataPaths` (checked against app/state.rs); this file treats None as nothing running.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::app::state::{in_force, lock, AppState};
use crate::mcp::host::AppToolHost;
use crate::mcp::http::{start_http_server, stop_http_server, HttpRunning};
use crate::mcp::socket::{socket_name, start_socket_server, wake_socket_server};
use crate::mcp::token::load_or_make_token;

/// What is running for MCP: the socket server's stop flag and name, and the HTTP server when it is on.
#[derive(Default)]
pub struct McpRunning {
    /// The stop flag of the socket server; None when it is not running.
    pub socket_stop: Option<Arc<AtomicBool>>,
    /// The name the socket server listens on; set when it runs.
    pub socket_name: String,
    /// The HTTP server; None when it is not running.
    pub http: Option<HttpRunning>,
}

/// Starts or stops the MCP servers so that they match the settings in force.
pub fn apply_mcp(state: &std::sync::Arc<AppState>) -> Result<(), String> {
    let settings = in_force(state);
    let want_socket = settings.mcp_on;
    let want_http = settings.mcp_on && settings.mcp_http_on;

    // Decide, and take out whatever must stop, under one short lock.
    let (stop_socket, stop_http, old_name, start_socket, start_http) = {
        let mut guard = lock(&state.mcp_running);
        let running = guard.get_or_insert_with(McpRunning::default);
        let stop_socket = if want_socket { None } else { running.socket_stop.take() };
        let stop_http = if want_http { None } else { running.http.take() };
        let start_socket = want_socket && running.socket_stop.is_none();
        let start_http = want_http && running.http.is_none();
        (stop_socket, stop_http, running.socket_name.clone(), start_socket, start_http)
    };

    if let Some(flag) = stop_socket {
        stop_socket_server(&flag, &old_name);
    }
    if let Some(running) = stop_http {
        stop_http_server(running);
    }

    if !start_socket && !start_http {
        return Ok(());
    }

    let token = load_or_make_token(&state.paths.token_file)?;

    if start_socket {
        let name = socket_name(&state.paths);
        let stop = Arc::new(AtomicBool::new(false));
        let host = Arc::new(AppToolHost { state: Arc::clone(state) });
        // CHOICE: the server thread is left running on its own; it ends when the stop flag is set.
        let _thread = start_socket_server(host, token.clone(), name.clone(), Arc::clone(&stop))?;
        let mut guard = lock(&state.mcp_running);
        let running = guard.get_or_insert_with(McpRunning::default);
        running.socket_stop = Some(stop);
        running.socket_name = name;
    }

    if start_http {
        let host = Arc::new(AppToolHost { state: Arc::clone(state) });
        let http = start_http_server(host, token)?;
        lock(&state.mcp_running)
            .get_or_insert_with(McpRunning::default)
            .http = Some(http);
    }

    Ok(())
}

/// Stops every MCP server that runs, whatever the settings say.
pub fn stop_all(state: &std::sync::Arc<AppState>) {
    let (socket, name, http) = {
        let mut guard = lock(&state.mcp_running);
        match guard.as_mut() {
            Some(running) => (running.socket_stop.take(), running.socket_name.clone(), running.http.take()),
            None => (None, String::new(), None),
        }
    };
    if let Some(flag) = socket {
        stop_socket_server(&flag, &name);
    }
    if let Some(running) = http {
        stop_http_server(running);
    }
}

/// Sets the socket server's stop flag and wakes it, so that its accept loop ends.
fn stop_socket_server(flag: &AtomicBool, name: &str) {
    flag.store(true, Ordering::SeqCst);
    wake_socket_server(name);
}
