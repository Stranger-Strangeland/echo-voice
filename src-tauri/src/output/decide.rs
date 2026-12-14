// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/output/decide.rs
//! Decides how a finished transcript is handed over: a paste, or the toast with a reason.

use crate::focus::kind::FocusKind;
use crate::types::status::ToastReason;
use crate::types::transcript::Transcript;

/// How the finished transcript will be handed over, decided before the paste is tried.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandoverPlan {
    /// Paste the text at the cursor.
    Paste,
    /// Show the toast, with the reason it is shown instead of pasting.
    Toast(ToastReason),
}

/// Decides the hand-over from the auto-paste setting, the focus kind and the permission to paste.
///
/// Auto-paste off gives the toast with reason AutoPasteOff. A secure field gives the toast with
/// reason Password. The focus being Other or Unknown gives the toast with reason NoField. An
/// editable field without permission gives the toast with reason NoPermission. Otherwise a paste
/// is planned; a paste that later fails is turned into the toast with reason PasteRefused by the
/// caller, which this function does not see.
#[must_use]
pub fn decide_handover(auto_paste: bool, focus: FocusKind, permitted: bool) -> HandoverPlan {
    if !auto_paste {
        return HandoverPlan::Toast(ToastReason::AutoPasteOff);
    }
    match focus {
        FocusKind::Secure => HandoverPlan::Toast(ToastReason::Password),
        FocusKind::Other | FocusKind::Unknown => HandoverPlan::Toast(ToastReason::NoField),
        FocusKind::Editable => {
            if permitted {
                HandoverPlan::Paste
            } else {
                HandoverPlan::Toast(ToastReason::NoPermission)
            }
        }
    }
}

/// The toast's heading for a reason.
#[must_use]
pub fn toast_heading(reason: ToastReason) -> &'static str {
    match reason {
        ToastReason::NoField => "No text field to paste into",
        ToastReason::Password => "Not pasted into a password field",
        ToastReason::AutoPasteOff => "Auto-paste is off",
        ToastReason::PasteRefused => "This app did not accept the paste",
        ToastReason::NoPermission => "Echo Voice needs the Accessibility permission to paste",
    }
}

/// The text handed over: the tidied text when there is one, else the model's text.
#[must_use]
pub fn handover_text(transcript: &Transcript) -> String {
    // CHOICE: the tidied text is used as it is, with no trimming, so the person gets what they saw.
    let text = match &transcript.tidy_text {
        Some(tidy) => tidy.clone(),
        None => transcript.text.clone(),
    };
    with_trailing_space(text)
}

/// Adds one space after a text that ends a sentence, so the next dictation does not run on from it.
///
/// 2026-12-14 (maintainer): "it needs to auto add a space after a full stop every time":
/// when he stopped and started again, the next transcript began hard against the last full stop. A
/// text ending in `.`, `?`, `!` or `…` (or one of them and a closing quote or bracket) gets one space;
/// an empty text, a text already ending in white space, or one ending in a word or list item, is left.
#[must_use]
pub fn with_trailing_space(text: String) -> String {
    let core = text.trim_end_matches(|c: char| matches!(c, '"' | '\'' | ')' | ']' | '\u{201D}' | '\u{2019}'));
    let ends_sentence = core.ends_with(['.', '?', '!', '\u{2026}']);
    if ends_sentence && !text.ends_with(char::is_whitespace) {
        format!("{text} ")
    } else {
        text
    }
}
