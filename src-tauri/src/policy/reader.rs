// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/policy/reader.rs
//! Reads and merges organisation policy from the system source and policy file.

use std::path::PathBuf;

use crate::policy::merge::merge_reports;
use crate::policy::parse::parse_policy_json;
use crate::policy::source_macos::read_managed_policy;
use crate::policy::source_windows::read_registry_policy;
use crate::types::policy::PolicyReport;
use crate::util::atomic::read_text;

/// Returns the fixed organisation policy file path for this operating system, if any.
pub fn policy_file_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        // CHOICE: treat an empty ProgramData variable the same as unset.
        let root = std::env::var_os("ProgramData").filter(|value| !value.is_empty())?;
        Some(PathBuf::from(root).join("Echo Voice").join("policy.json"))
    }
    #[cfg(target_os = "macos")]
    {
        Some(PathBuf::from(
            "/Library/Application Support/Echo Voice/policy.json",
        ))
    }
    #[cfg(target_os = "linux")]
    {
        Some(PathBuf::from("/etc/echo-voice/policy.json"))
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        None
    }
}

fn read_file_policy() -> Option<PolicyReport> {
    let path = policy_file_path()?;
    let source = path.to_string_lossy().into_owned();
    match read_text(&path) {
        Ok(None) => None,
        Ok(Some(text)) => Some(parse_policy_json(&text, &source)),
        Err(reason) => {
            // CHOICE: strip any trailing full stop from the error text before adding one.
            let trimmed = reason.trim_end_matches('.');
            let mut report = PolicyReport::default();
            report
                .problems
                .push(format!("{source} could not be read: {trimmed}."));
            Some(report)
        }
    }
}

/// Reads the organisation policy from the system source and policy file and merges them.
pub fn read_policy() -> PolicyReport {
    let system_report = read_registry_policy().or_else(read_managed_policy);
    let file_report = read_file_policy();
    match (system_report, file_report) {
        (Some(first), Some(second)) => merge_reports(&first, &second),
        (Some(first), None) => first,
        (None, Some(second)) => second,
        (None, None) => PolicyReport::default(),
    }
}
