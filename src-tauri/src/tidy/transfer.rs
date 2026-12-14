// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/tidy/transfer.rs
//! Export and import of the tidy rules table, so rules can be shared between installs (2026-12-14,
//! maintainer: "import/export controls for the rules list").
//!
//! The file is JSON: `{ "format": "echo-voice-tidy-rules", "version": 3, "exportedUtc": "...Z", "rules": [...] }`.
//! An import replaces the whole table, after the window has asked the person. It is checked in full first
//! and nothing changes when any part is refused. The starting rules always survive: one the file leaves out
//! is put back in its place, and one the file holds keeps its id and kind but takes the file's switch,
//! phrases, options, note and place. Hit counts start at 0, since they belong to the other install.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::tidy::builtin::{builtin_rules, is_builtin_id, upgrade_layout_phrases, upgrade_repeat_exceptions, with_missing_builtins};
use crate::tidy::rules::{validate_rule, MAX_RULES};
use crate::tidy::store::TIDY_FILE_VERSION;
use crate::types::tidy::{TidyRule, TidySource};
use crate::util::time::{compact_utc, iso_utc};

/// The `format` an export carries, and an import must carry.
pub const EXPORT_FORMAT: &str = "echo-voice-tidy-rules";

/// The exported file.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TidyExport {
    pub format: String,
    pub version: u32,
    pub exported_utc: String,
    pub rules: Vec<TidyRule>,
}

/// The table as an export file's text (pretty JSON).
pub fn export_text(rules: &[TidyRule], now_ms: i64) -> Result<String, String> {
    let file = TidyExport {
        format: EXPORT_FORMAT.to_string(),
        version: TIDY_FILE_VERSION,
        exported_utc: iso_utc(now_ms),
        rules: rules.to_vec(),
    };
    serde_json::to_string_pretty(&file).map_err(|error| format!("The tidy rules could not be written out: {error}."))
}

/// A short name for a rule in a refusal: its place and what it finds.
fn rule_name(index: usize, rule: &TidyRule) -> String {
    let find: String = rule.find.chars().take(40).collect();
    if find.is_empty() {
        format!("Rule {}", index + 1)
    } else {
        format!("Rule {} (\"{find}\")", index + 1)
    }
}

/// Reads an export file's text and gives the table it would become, or a plain reason it is refused.
pub fn parse_import(text: &str, now_ms: i64) -> Result<Vec<TidyRule>, String> {
    let text = text.trim_start_matches('\u{feff}');
    let value: Value = serde_json::from_str(text)
        .map_err(|_| "This file is not an Echo Voice tidy rules file: it is not readable JSON.".to_string())?;
    if value.get("format").and_then(Value::as_str) != Some(EXPORT_FORMAT) {
        return Err("This file is not an Echo Voice tidy rules file. Use a file made with Export in the Tidy tab.".to_string());
    }
    let version = value
        .get("version")
        .and_then(Value::as_u64)
        .ok_or_else(|| "This tidy rules file has no version, so it cannot be read safely.".to_string())?;
    if version > u64::from(TIDY_FILE_VERSION) {
        return Err("This tidy rules file was made by a newer Echo Voice. Update Echo Voice, then import it.".to_string());
    }
    let items = value
        .get("rules")
        .and_then(Value::as_array)
        .ok_or_else(|| "This tidy rules file holds no list of rules.".to_string())?;
    if items.len() > MAX_RULES {
        return Err(format!("This file holds {} rules; the table takes {MAX_RULES} at most.", items.len()));
    }

    let builtins = builtin_rules();
    let mut rules: Vec<TidyRule> = Vec::with_capacity(items.len());
    let mut next_number = 1u32;
    for (index, item) in items.iter().enumerate() {
        let mut rule: TidyRule = serde_json::from_value(item.clone())
            .map_err(|error| format!("Rule {} in the file could not be read: {error}.", index + 1))?;
        rule.hits = 0;
        if rule.id.starts_with("builtin-") {
            let Some(start) = builtins.iter().find(|b| b.id == rule.id) else {
                return Err(format!(
                    "{} has a starting-rule id this version of Echo Voice does not know ({}).",
                    rule_name(index, &rule),
                    rule.id
                ));
            };
            if rules.iter().any(|r| r.id == rule.id) {
                return Err(format!("{} repeats the starting rule {}.", rule_name(index, &rule), rule.id));
            }
            if rule.kind != start.kind {
                return Err(format!("{} changes the kind of a starting rule, which is not allowed.", rule_name(index, &rule)));
            }
            rule.source = TidySource::BuiltIn;
            rule.created_utc = start.created_utc.clone();
        } else {
            if rule.source == TidySource::BuiltIn {
                rule.source = TidySource::Person;
            }
            if rule.id.is_empty() || is_builtin_id(&rule.id) || rules.iter().any(|r| r.id == rule.id) {
                rule.id = loop {
                    let id = format!("r-{}-{next_number}", compact_utc(now_ms));
                    next_number += 1;
                    if !rules.iter().any(|r| r.id == id) && !items.iter().any(|i| i.get("id").and_then(Value::as_str) == Some(&id)) {
                        break id;
                    }
                };
            }
            if rule.created_utc.is_empty() {
                rule.created_utc = iso_utc(now_ms);
            }
        }
        validate_rule(&rule).map_err(|reason| format!("{}: {reason}", rule_name(index, &rule)))?;
        rules.push(rule);
    }

    if version < 2 {
        upgrade_repeat_exceptions(&mut rules);
    }
    if version < 3 {
        upgrade_layout_phrases(&mut rules);
    }
    let rules = with_missing_builtins(rules);
    if rules.len() > MAX_RULES {
        return Err(format!(
            "With the starting rules put back, this file would make {} rules; the table takes {MAX_RULES} at most.",
            rules.len()
        ));
    }
    Ok(rules)
}
