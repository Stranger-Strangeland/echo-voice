// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/focus/kind.rs
//! The kinds of focused field a probe reports, and the trait each system's focus probe implements.

/// What kind of field has the focus, as this system's accessibility API reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusKind {
    /// A field that takes text, so a paste may go into it.
    Editable,
    /// A password or other secure field, so nothing is pasted into it.
    Secure,
    /// The focus is on something that does not take text.
    Other,
    /// The focus could not be read on this system.
    Unknown,
}

/// Asks this system's accessibility API about the field that has the focus.
pub trait FocusProbe: Send {
    /// The kind of field that has the focus right now.
    fn focus_kind(&self) -> FocusKind;
    /// A string that stays the same while the focus stays in that field.
    fn field_id(&self) -> Option<String>;
    /// The field's text when it is Editable, at most `FIELD_TEXT_MAX` characters.
    fn field_text(&self) -> Option<String>;
    /// Whether this app is allowed to read the focus on this system.
    fn permitted(&self) -> bool;
    /// Asks this system for permission to read the focus, showing its prompt where there is one, and returns whether the app may read it.
    fn ask_permission(&self) -> bool;
}

/// The probe used when a system has none: every question gets the answer that changes nothing.
pub struct UnknownProbe;

// A system with no probe knows nothing about the focus and refuses nothing.
impl FocusProbe for UnknownProbe {
    fn focus_kind(&self) -> FocusKind {
        FocusKind::Unknown
    }

    fn field_id(&self) -> Option<String> {
        None
    }

    fn field_text(&self) -> Option<String> {
        None
    }

    fn permitted(&self) -> bool {
        true
    }

    fn ask_permission(&self) -> bool {
        true
    }
}

/// The most characters of a field's text a probe reports.
pub const FIELD_TEXT_MAX: usize = 100_000;
