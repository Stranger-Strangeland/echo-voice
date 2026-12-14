// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/focus/windows.rs
//! The Windows focus probe, which asks UI Automation about the field that has the focus.

use crate::focus::kind::{FocusKind, FocusProbe, UnknownProbe, FIELD_TEXT_MAX};

#[cfg(target_os = "windows")]
use uiautomation::patterns::{UITextPattern, UIValuePattern};
#[cfg(target_os = "windows")]
use uiautomation::UIAutomation;

/// Gives a probe for this system: on Windows one that asks UI Automation, elsewhere the
/// unknown probe, which answers Unknown and permits everything.
pub fn new_probe() -> Box<dyn FocusProbe> {
    #[cfg(target_os = "windows")]
    {
        Box::new(WindowsProbe)
    }
    #[cfg(not(target_os = "windows"))]
    {
        Box::new(UnknownProbe)
    }
}

/// The Windows probe. Every query opens UI Automation afresh, so a field that has gone away
/// between calls is simply reported as Unknown rather than held on to.
#[cfg(target_os = "windows")]
struct WindowsProbe;

#[cfg(target_os = "windows")]
impl WindowsProbe {
    /// The focused element, or None when UI Automation cannot be opened or has no focus.
    // Checked against uiautomation 0.25.3 source (UIAutomation::new and get_focused_element
    // both return Result); not compiled on macOS.
    fn focused() -> Option<uiautomation::UIElement> {
        let automation = UIAutomation::new().ok()?;
        automation.get_focused_element().ok()
    }

    /// True when the element has a Value pattern that is not read-only, or a Text pattern.
    // Checked against uiautomation 0.25.3 source: get_pattern::<T>() returns Result<T>, and
    // UIValuePattern::is_readonly() returns Result<bool>; not compiled on macOS.
    fn editable(element: &uiautomation::UIElement) -> bool {
        if let Ok(value) = element.get_pattern::<UIValuePattern>() {
            // A Value pattern whose read-only flag cannot be read counts as read-only.
            if matches!(value.is_readonly(), Ok(false)) {
                return true;
            }
        }
        element.get_pattern::<UITextPattern>().is_ok()
    }
}

#[cfg(target_os = "windows")]
impl FocusProbe for WindowsProbe {
    fn focus_kind(&self) -> FocusKind {
        let Some(element) = Self::focused() else {
            return FocusKind::Unknown;
        };
        // Checked against uiautomation 0.25.3 source: is_password() returns Result<bool>.
        if element.is_password().unwrap_or(false) {
            return FocusKind::Secure;
        }
        if Self::editable(&element) {
            FocusKind::Editable
        } else {
            FocusKind::Other
        }
    }

    fn field_id(&self) -> Option<String> {
        let element = Self::focused()?;
        // Checked against uiautomation 0.25.3 source: get_runtime_id() returns Result<Vec<i32>>.
        let id = element.get_runtime_id().ok()?;
        let parts: Vec<String> = id.iter().map(|n| n.to_string()).collect();
        if parts.is_empty() {
            return None;
        }
        Some(parts.join("."))
    }

    fn field_text(&self) -> Option<String> {
        let element = Self::focused()?;
        // Checked against uiautomation 0.25.3 source: UIValuePattern::get_value() returns
        // Result<String>; UITextRange::get_text(max_length: i32) returns Result<String>.
        let text = match element.get_pattern::<UIValuePattern>() {
            Ok(value) => value.get_value().ok(),
            Err(_) => None,
        };
        let text = match text {
            Some(text) => Some(text),
            None => {
                let range = element.get_pattern::<UITextPattern>().ok()?.get_document_range().ok()?;
                range.get_text(FIELD_TEXT_MAX as i32).ok()
            }
        }?;
        // CHOICE: the text is cut to the shared limit so a huge document is not held whole.
        let mut cut = text;
        if cut.chars().count() > FIELD_TEXT_MAX {
            cut = cut.chars().take(FIELD_TEXT_MAX).collect();
        }
        Some(cut)
    }

    /// Windows needs no Accessibility permission for UI Automation, so this is always true.
    fn permitted(&self) -> bool {
        true
    }

    /// There is nothing to ask for on Windows, so this is always true.
    fn ask_permission(&self) -> bool {
        true
    }
}
