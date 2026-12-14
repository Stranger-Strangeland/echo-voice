// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/policy/source_windows.rs
//! Reads organisation policy values from the Windows registry.

#[cfg(target_os = "windows")]
use crate::policy::parse::policy_from_pairs;
#[cfg(target_os = "windows")]
use crate::types::policy::Policy;
use crate::types::policy::PolicyReport;
#[cfg(target_os = "windows")]
use serde_json::Value;
// Checked against winreg 0.56.0 source: RegKey::predef, open_subkey, enum_values (items are
// io::Result<(String, RegValue)>), RegValue::vtype, RegType variants and get_value::<T, _> for
// String, u32, u64 and Vec<String>; not compiled on macOS.
#[cfg(target_os = "windows")]
use winreg::enums::{RegType, HKEY_LOCAL_MACHINE};
#[cfg(target_os = "windows")]
use winreg::RegKey;

#[cfg(target_os = "windows")]
const REGISTRY_PATH: &str = "Software\\Policies\\Ridgelines Research\\Echo Voice";
#[cfg(target_os = "windows")]
const SOURCE_NAME: &str = "registry";

/// Reads the organisation policy from the Windows registry, or returns `None` when absent or on other systems.
pub fn read_registry_policy() -> Option<PolicyReport> {
    #[cfg(target_os = "windows")]
    {
        read_windows_registry()
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

#[cfg(target_os = "windows")]
fn read_windows_registry() -> Option<PolicyReport> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = match hklm.open_subkey(REGISTRY_PATH) {
        Ok(key) => key,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return None,
        Err(err) => {
            return Some(PolicyReport {
                policy: Policy::default(),
                entries: Vec::new(),
                problems: vec![format!("{SOURCE_NAME} could not be read: {err}.")],
            });
        }
    };

    let mut pairs: Vec<(String, Value)> = Vec::new();
    let mut read_problems: Vec<String> = Vec::new();

    for entry in key.enum_values() {
        match entry {
            Ok((name, reg_val)) => {
                // CHOICE: map unexpected registry value types to Value::Null so policy_from_pairs reports them as bad values.
                let value = match reg_val.vtype {
                    RegType::REG_SZ | RegType::REG_EXPAND_SZ => key
                        .get_value::<String, _>(&name)
                        .map(Value::String)
                        .unwrap_or(Value::Null),
                    RegType::REG_DWORD => key
                        .get_value::<u32, _>(&name)
                        .map(Value::from)
                        .unwrap_or(Value::Null),
                    RegType::REG_QWORD => key
                        .get_value::<u64, _>(&name)
                        .map(Value::from)
                        .unwrap_or(Value::Null),
                    RegType::REG_MULTI_SZ => key
                        .get_value::<Vec<String>, _>(&name)
                        // A MULTI_SZ list reads with one empty entry at its end; those are dropped.
                        .map(|items| {
                            Value::Array(
                                items
                                    .into_iter()
                                    .filter(|item| !item.is_empty())
                                    .map(Value::String)
                                    .collect(),
                            )
                        })
                        .unwrap_or(Value::Null),
                    _ => Value::Null,
                };
                pairs.push((name, value));
            }
            Err(err) => {
                // CHOICE: record per-value read failures alongside parsed policy problems.
                read_problems.push(format!("{SOURCE_NAME} could not be read: {err}."));
            }
        }
    }

    let mut report = policy_from_pairs(&pairs, SOURCE_NAME);
    report.problems.extend(read_problems);
    Some(report)
}
