// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/types/settings.rs
//! The shapes of the person's settings, hotkeys and effective settings, as they cross into the window.
use serde::{Deserialize, Serialize};

/// How text is handed over: by paste keystroke, or by typing it one key at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PasteMethod {
    Paste,
    Type,
}

/// Which spelling the text is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Spelling {
    Australian,
    British,
    AsModel,
}

/// Where the recording pill sits on the screen, or that it is off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PillPlace {
    Bottom,
    Top,
    Off,
}

/// Shortcuts are written as "Control+Alt+Space": modifiers Control, Alt, Shift, Super, joined by "+", then one key.
/// 2026-12-13 (maintainer): a shortcut may also be two or more modifiers alone, "Control+Shift" (macOS only).
/// 2026-12-14 (maintainer): a modifier alone may name its side, "LeftControl+LeftShift" or "RightShift+RightSuper".
/// A plain "Control" means either side, so an older "Control+Shift" still works. A shortcut with a key keeps no sides,
/// because the system's registration cannot tell the two keys apart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Hotkeys {
    /// The shortcut that starts and stops listening.
    pub toggle: String,
    /// A separate stop key; None means the toggle key also stops.
    pub stop: Option<String>,
    /// The shortcut that pastes the last transcript again.
    pub paste_last: String,
    /// 2026-12-13 (maintainer): works like the toggle key, but the text is typed out key by key
    /// instead of pasted (password fields, apps that block paste). A settings file without it loads the default.
    pub type_out: String,
    /// The hold time in milliseconds: 200 to 1000 in steps of 100.
    pub hold_ms: u32,
}

impl Default for Hotkeys {
    fn default() -> Self {
        Hotkeys {
            toggle: "Control+Alt+Space".to_string(),
            stop: None,
            paste_last: "Control+Alt+V".to_string(),
            type_out: "Control+Alt+T".to_string(),
            hold_ms: 400,
        }
    }
}

/// The person's own settings, as saved in `settings.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// The shortcuts for listening and pasting.
    pub hotkeys: Hotkeys,
    /// The microphone's name; None follows the system default.
    pub microphone: Option<String>,
    /// 1 to 60.
    pub max_recording_minutes: u32,
    /// The speech model's identifier.
    pub model_id: String,
    /// For a model with a language choice (Nordlyd): "nb", "nn" or "nb-en". None uses the model's first choice.
    pub model_language: Option<String>,
    /// Whether the tidy rules (`tidy/`) tidy the text after the speech model. Replaces the clean-up
    /// model's `cleanupOn` (2026-12-14, maintainer); an old settings file's `cleanupOn`, `cleanupKeepPercent` and
    /// `cleanupIdleSeconds` are ignored when it loads, and `tidyOn` starts on.
    pub tidy_on: bool,
    /// Whether the text is pasted into the field the person was using.
    pub auto_paste: bool,
    /// Whether the text is pasted by keystroke or typed.
    pub paste_method: PasteMethod,
    /// Whether the clipboard is put back after a paste.
    pub restore_clipboard: bool,
    /// 0 means "stay until I choose"; otherwise 5 to 60.
    pub toast_seconds: u32,
    /// The spelling the text is written in.
    pub spelling: Spelling,
    /// Whether the dictionary learns from the person's corrections.
    pub learning_on: bool,
    /// Set from the tray's Pause learning.
    pub learning_paused: bool,
    /// Whether corrections made in other apps may be learned.
    pub watch_other_apps: bool,
    /// 2 to 5.
    pub learn_after: u32,
    /// One of the retention steps, at most 43,200.
    pub retention_minutes: u32,
    /// Whether the MCP server is on.
    pub mcp_on: bool,
    /// Whether the MCP HTTP address is on.
    pub mcp_http_on: bool,
    /// Whether MCP clients may add words to the dictionary.
    pub mcp_dictionary_add: bool,
    /// Whether MCP clients may add, change, move and remove tidy rules (2026-12-14). Off to begin with.
    pub mcp_tidy_edit: bool,
    /// Whether Echo Voice starts when the person logs in.
    pub start_at_login: bool,
    /// Whether the app stays in the Dock while the main window is hidden.
    pub always_in_dock: bool,
    /// Where the recording pill sits.
    pub pill_place: PillPlace,
    /// Whether the first-run screens have been finished.
    pub first_run_done: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            hotkeys: Hotkeys::default(),
            microphone: None,
            max_recording_minutes: 30,
            model_id: "whisper-large-v3-turbo".to_string(),
            model_language: None,
            tidy_on: true,
            auto_paste: true,
            paste_method: PasteMethod::Paste,
            restore_clipboard: true,
            toast_seconds: 20,
            spelling: Spelling::Australian,
            learning_on: true,
            learning_paused: false,
            watch_other_apps: true,
            learn_after: 2,
            retention_minutes: 4320,
            mcp_on: false,
            mcp_http_on: false,
            mcp_dictionary_add: false,
            mcp_tidy_edit: false,
            start_at_login: false,
            always_in_dock: false,
            pill_place: PillPlace::Bottom,
            first_run_done: false,
        }
    }
}

/// The settings in force after the organisation policy, with the names of the locked fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Effective {
    /// The settings the app uses, with the policy applied.
    pub settings: Settings,
    /// Field names of `Settings` as the window sees them, for example "mcpOn", "autoPaste", "retentionMinutes".
    pub locked: Vec<String>,
    /// The retention steps the person may choose, in minutes, smallest first.
    pub retention_choices: Vec<u32>,
    /// False when the policy hides model downloads.
    pub download_allowed: bool,
    /// False when the policy's `cleanup_model: off` switches the tidy rules off (the policy key keeps its
    /// old name so existing policy files still mean something).
    pub tidy_allowed: bool,
}

/// A hotkey that cannot be used, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyProblem {
    /// "toggle", "stop", "pasteLast" or "typeOut".
    pub field: String,
    /// One sentence saying why the shortcut cannot be used.
    pub message: String,
}
