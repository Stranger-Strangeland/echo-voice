// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/types/status.rs
//! The status, pill, toast, notice and About types the window and the app share.
use serde::{Deserialize, Serialize};
use crate::types::policy::PolicyReport;

/// The state the app is in, as the window and the tray show it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    Ready,
    Listening,
    Working,
    NeedsAttention,
}

/// What the window shows about the app's state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub phase: Phase,
    pub model_id: String,
    pub model_name: String,
    pub retention_minutes: u32,
    /// Transcripts still held.
    pub held: u32,
    /// One sentence when the phase is NeedsAttention.
    pub attention: Option<String>,
    pub mcp_on: bool,
    pub learning_paused: bool,
}

/// Sent to the recording pill about ten times a second while listening.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PillUpdate {
    /// The last two lines of live text.
    pub live_text: String,
    /// 0 to 1.
    pub level: f32,
    pub seconds: f32,
    /// A one-line note: the time limit, falling behind.
    pub note: Option<String>,
}

/// Why a finished transcript could not be pasted, so the toast can say what to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToastReason {
    NoField,
    Password,
    AutoPasteOff,
    PasteRefused,
    NoPermission,
}

/// What the toast shows for one transcript that was not pasted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToastData {
    pub transcript_id: String,
    pub text: String,
    pub heading: String,
    pub reason: ToastReason,
    /// 0 means stay until the person chooses.
    pub hide_after_seconds: u32,
}

/// The kind of a note shown in the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NoticeKind {
    Info,
    Learned,
    Problem,
}

/// A short note shown in the window, with Undo when a word was learned.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Notice {
    pub kind: NoticeKind,
    pub text: String,
    /// The learned entry's id, for Undo.
    pub undo_id: Option<String>,
}

/// A microphone the person can choose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MicInfo {
    pub name: String,
    pub is_default: bool,
}

/// One model download, as recorded in `network.jsonl`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkUse {
    pub utc: String,
    pub host: String,
    pub model_id: String,
}

/// One model or library by name, with its licence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LicenceLine {
    pub name: String,
    pub licence: String,
}

/// What the About page shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct About {
    pub version: String,
    pub network: Vec<NetworkUse>,
    pub policy: PolicyReport,
    pub data_folder: String,
    pub licences: Vec<LicenceLine>,
}
