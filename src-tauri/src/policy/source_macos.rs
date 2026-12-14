// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/policy/source_macos.rs
//! Reads the macOS managed preferences policy file.

use crate::types::policy::PolicyReport;

#[cfg(target_os = "macos")]
use std::path::Path;

#[cfg(target_os = "macos")]
use serde_json::{Map, Number, Value};

#[cfg(target_os = "macos")]
use crate::policy::parse::policy_from_pairs;

#[cfg(target_os = "macos")]
const MANAGED_PLIST_PATH: &str = "/Library/Managed Preferences/au.ridgelines.echo-voice.plist";

#[cfg(target_os = "macos")]
const SOURCE_NAME: &str = "managed preferences";

/// Reads the macOS managed preferences policy file, returning `None` when absent or on other systems.
pub fn read_managed_policy() -> Option<PolicyReport> {
    read_managed_policy_os()
}

#[cfg(target_os = "macos")]
fn read_managed_policy_os() -> Option<PolicyReport> {
    let path = Path::new(MANAGED_PLIST_PATH);
    // CHOICE: check metadata first so missing files return None before plist parsing runs.
    match std::fs::metadata(path) {
        Ok(_) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return None,
        Err(err) => return Some(unreadable_report(&err.to_string())),
    }

    // Checked in plist 1.10.5 value.rs: Value::from_file(AsRef<Path>) -> Result<Value, Error>; Error implements Display.
    let value = match plist::Value::from_file(path) {
        Ok(value) => value,
        Err(err) => return Some(unreadable_report(&err.to_string())),
    };

    // Checked in plist 1.10.5 value.rs / dictionary.rs: plist::Value::as_dictionary return type exists with the used signature.
    let Some(dict) = value.as_dictionary() else {
        return Some(unreadable_report("top-level value is not a dictionary"));
    };

    // Checked in plist 1.10.5 value.rs / dictionary.rs: plist::Dictionary::iter item types exists with the used signature.
    let pairs: Vec<(String, Value)> = dict
        .iter()
        .map(|(key, item)| (key.clone(), plist_to_json(item)))
        .collect();

    Some(policy_from_pairs(&pairs, SOURCE_NAME))
}

#[cfg(not(target_os = "macos"))]
fn read_managed_policy_os() -> Option<PolicyReport> {
    None
}

#[cfg(target_os = "macos")]
fn unreadable_report(reason: &str) -> PolicyReport {
    let clean = reason.trim_end_matches('.');
    PolicyReport {
        problems: vec![format!("{SOURCE_NAME} could not be read: {clean}.")],
        ..PolicyReport::default()
    }
}

#[cfg(target_os = "macos")]
fn plist_to_json(value: &plist::Value) -> Value {
    if let Some(text) = value.as_string() {
        return Value::String(text.to_owned());
    }
    if let Some(num) = value.as_unsigned_integer() {
        return Value::Number(Number::from(num));
    }
    // Checked in plist 1.10.5 value.rs / dictionary.rs: plist::Value::as_signed_integer exists with the used signature.
    if let Some(num) = value.as_signed_integer() {
        return Value::Number(Number::from(num));
    }
    // Checked in plist 1.10.5 value.rs / dictionary.rs: plist::Value::as_boolean exists with the used signature.
    if let Some(flag) = value.as_boolean() {
        return Value::Bool(flag);
    }
    // Checked in plist 1.10.5 value.rs / dictionary.rs: plist::Value::as_real exists with the used signature.
    if let Some(real) = value.as_real() {
        return Number::from_f64(real).map_or(Value::Null, Value::Number);
    }
    if let Some(items) = value.as_array() {
        return Value::Array(items.iter().map(plist_to_json).collect());
    }
    // Checked in plist 1.10.5 value.rs / dictionary.rs: plist::Value::as_dictionary exists with the used signature.
    if let Some(dict) = value.as_dictionary() {
        let mut map = Map::new();
        for (key, item) in dict.iter() {
            map.insert(key.clone(), plist_to_json(item));
        }
        return Value::Object(map);
    }
    // CHOICE: non-JSON plist types (data, date, uid) map to null so policy_from_pairs rejects them cleanly.
    Value::Null
}
