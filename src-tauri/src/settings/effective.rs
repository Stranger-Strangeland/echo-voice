// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/settings/effective.rs
//! Works out the settings in force after the organisation policy, and keeps locked fields from changing.

use crate::models::catalogue::{speech_models, DEFAULT_MODEL_ID};
use crate::settings::limits::{clamp_retention, clamp_settings, retention_choices};
use crate::types::policy::{Allow, Policy};
use crate::types::settings::{Effective, Settings};

/// The names of the fields a policy can lock, as the window sees them, in a fixed order.
pub const LOCK_NAMES: [&str; 9] = [
    "mcpOn",
    "mcpHttpOn",
    "mcpDictionaryAdd",
    "mcpTidyEdit",
    "retentionMinutes",
    "autoPaste",
    "watchOtherApps",
    "learningOn",
    "tidyOn",
];

fn is_off(value: Option<Allow>) -> bool {
    value == Some(Allow::Off)
}

/// Says whether the policy lets a model be used or installed (the `models_allowed` rule).
pub fn model_allowed(policy: &Policy, model_id: &str, installed: &[String]) -> bool {
    let list = match &policy.models_allowed {
        None => return true,
        Some(list) => list,
    };
    if list.iter().any(|id| id == model_id) {
        return true;
    }
    // Whisper Large stays allowed unless the list leaves it out and an allowed model is installed.
    if model_id == DEFAULT_MODEL_ID {
        return !installed.iter().any(|id| list.contains(id));
    }
    false
}

/// Applies the policy to the settings (after `clamp_settings`) and names the locked fields.
pub fn apply_policy(settings: &Settings, policy: &Policy, installed: &[String]) -> Effective {
    let mut s = clamp_settings(settings);
    let mut locked: Vec<&str> = Vec::new();

    if is_off(policy.mcp) {
        s.mcp_on = false;
        s.mcp_http_on = false;
        s.mcp_dictionary_add = false;
        s.mcp_tidy_edit = false;
        locked.extend(["mcpOn", "mcpHttpOn", "mcpDictionaryAdd", "mcpTidyEdit"]);
    }
    if is_off(policy.mcp_http) {
        s.mcp_http_on = false;
        locked.push("mcpHttpOn");
    }
    if is_off(policy.mcp_dictionary_add) {
        s.mcp_dictionary_add = false;
        locked.push("mcpDictionaryAdd");
    }
    if is_off(policy.mcp_tidy_edit) {
        s.mcp_tidy_edit = false;
        locked.push("mcpTidyEdit");
    }

    // Retention: the cap sets the choices; the default is used once, before the first run is done.
    let choices = retention_choices(policy.max_retention);
    let largest = choices.last().copied().unwrap_or(1);
    let mut minutes = s.retention_minutes;
    if !s.first_run_done {
        if let Some(default) = policy.default_retention {
            minutes = default;
        }
    }
    s.retention_minutes = clamp_retention(minutes.min(largest));
    if choices.len() <= 1 {
        locked.push("retentionMinutes");
    }

    if is_off(policy.auto_paste) {
        s.auto_paste = false;
        locked.push("autoPaste");
    }
    if is_off(policy.learn_from_other_apps) {
        s.watch_other_apps = false;
        locked.push("watchOtherApps");
    }
    if is_off(policy.learning) {
        s.learning_on = false;
        s.watch_other_apps = false;
        locked.push("learningOn");
        locked.push("watchOtherApps");
    }

    // The policy key keeps its old name, `cleanup_model`; "off" now locks the tidy rules off.
    let tidy_allowed = !is_off(policy.cleanup_model);
    if !tidy_allowed {
        s.tidy_on = false;
        locked.push("tidyOn");
    }
    let download_allowed = !is_off(policy.model_download);

    // A model the policy leaves out is replaced by the first allowed installed one, in catalogue order.
    if !model_allowed(policy, &s.model_id, installed) {
        let pick = speech_models()
            .into_iter()
            .find(|m| installed.contains(&m.id) && model_allowed(policy, &m.id, installed));
        s.model_id = match pick {
            Some(info) => info.id,
            None => DEFAULT_MODEL_ID.to_string(), // CHOICE: with none installed and allowed, fall back to Whisper Large
        };
    }

    let locked: Vec<String> = LOCK_NAMES
        .iter()
        .filter(|name| locked.contains(name))
        .map(|name| name.to_string())
        .collect();

    Effective {
        settings: s,
        locked,
        retention_choices: choices,
        download_allowed,
        tidy_allowed,
    }
}

/// Returns `new` with the old value of every locked field.
pub fn keep_locked(old: &Settings, new: &Settings, locked: &[String]) -> Settings {
    let mut out = new.clone();
    for name in locked {
        match name.as_str() {
            "mcpOn" => out.mcp_on = old.mcp_on,
            "mcpHttpOn" => out.mcp_http_on = old.mcp_http_on,
            "mcpDictionaryAdd" => out.mcp_dictionary_add = old.mcp_dictionary_add,
            "mcpTidyEdit" => out.mcp_tidy_edit = old.mcp_tidy_edit,
            "retentionMinutes" => out.retention_minutes = old.retention_minutes,
            "autoPaste" => out.auto_paste = old.auto_paste,
            "watchOtherApps" => out.watch_other_apps = old.watch_other_apps,
            "learningOn" => out.learning_on = old.learning_on,
            "tidyOn" => out.tidy_on = old.tidy_on,
            _ => {}
        }
    }
    out
}
