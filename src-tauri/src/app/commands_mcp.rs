// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/commands_mcp.rs
//! The window's commands for MCP: its state, its switches and a new token.

use std::path::PathBuf;
use std::sync::Arc;

use tauri::{AppHandle, Manager};

use crate::app::settings_flow::{off_main, save_person_settings};
use crate::app::state::{in_force, lock, AppState};
use crate::mcp::http::MCP_PORT;
use crate::mcp::servers::{apply_mcp, stop_all};
use crate::mcp::token::make_token;
use crate::types::mcp::{McpCall, McpInfo};
use crate::types::settings::Settings;

/// The four MCP field names the window uses, in the order they are shown.
const MCP_LOCK_NAMES: [&str; 4] = ["mcpOn", "mcpHttpOn", "mcpDictionaryAdd", "mcpTidyEdit"];

/// The full path of the `echo-voice-mcp` program beside the running app.
fn bridge_path() -> PathBuf {
    // CHOICE: the block says the running program's folder; the current program's
    // parent is that folder.
    let mut path = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    path.push("echo-voice-mcp");
    if cfg!(windows) {
        path.set_extension("exe");
    }
    path
}

/// The token read from the token file, when the HTTP address is on.
fn token_when_on(state: &AppState, http_on: bool) -> String {
    if !http_on {
        return String::new();
    }
    // Checked at compile, 2026-12-12 (mcp/token.rs writes the hex text alone): the token file holds the token as plain text; read it whole.
    std::fs::read_to_string(&state.paths.token_file)
        .map(|text| text.trim().to_string())
        .unwrap_or_default()
}

/// The locked names among the three MCP names, from the settings in force.
fn locked_names(state: &AppState) -> Vec<String> {
    let effective = lock(&state.effective);
    MCP_LOCK_NAMES
        .iter()
        .filter(|name| effective.locked.iter().any(|held| held == *name))
        .map(|name| name.to_string())
        .collect()
}

/// The MCP information shown in Settings > MCP.
fn mcp_info(state: &AppState) -> McpInfo {
    let settings = in_force(state);
    let http_on = settings.mcp_http_on;
    let calls: Vec<McpCall> = lock(&state.mcp_calls).clone();
    McpInfo {
        on: settings.mcp_on,
        http_on,
        dictionary_add: settings.mcp_dictionary_add,
        tidy_edit: settings.mcp_tidy_edit,
        port: MCP_PORT,
        token: token_when_on(state, http_on),
        bridge_path: bridge_path().to_string_lossy().into_owned(),
        calls,
        locked: locked_names(state),
    }
}

/// The MCP state shown in Settings > MCP: the switches, the port, the token when
/// the HTTP address is on, the bridge's path, the last calls and the locked names.
#[tauri::command]
pub fn get_mcp(app: AppHandle) -> McpInfo {
    let state: Arc<AppState> = app.state::<Arc<AppState>>().inner().clone();
    mcp_info(&state)
}

/// Turns MCP, its HTTP address, its dictionary adding or its tidy rule editing on or off, and returns
/// the new state.
///
/// Async, so the window is not frozen while the servers start or stop (Tauri runs a plain command on the main thread).
#[tauri::command]
pub async fn set_mcp(
    app: AppHandle,
    on: bool,
    http_on: bool,
    dictionary_add: bool,
    tidy_edit: bool,
) -> Result<McpInfo, String> {
    off_main(move || {
        let state: Arc<AppState> = app.state::<Arc<AppState>>().inner().clone();
        let mut new: Settings = in_force(&state);
        new.mcp_on = on;
        new.mcp_http_on = http_on;
        new.mcp_dictionary_add = dictionary_add;
        new.mcp_tidy_edit = tidy_edit;
        save_person_settings(&app, new)?;
        Ok(mcp_info(&state))
    })
    .await
}

/// Makes a new bearer token for the HTTP address and restarts the MCP servers.
#[tauri::command]
pub async fn new_mcp_token(app: AppHandle) -> Result<McpInfo, String> {
    off_main(move || {
        let state: Arc<AppState> = app.state::<Arc<AppState>>().inner().clone();
        make_token(&state.paths.token_file)?;
        stop_all(&state);
        apply_mcp(&state)?;
        Ok(mcp_info(&state))
    })
    .await
}
