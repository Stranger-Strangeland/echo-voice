// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/handover_flow.rs
//! Hands a finished transcript over by paste, by the paste toast, or by copy, and starts the watch after a paste.

use std::sync::Arc;

use tauri::{AppHandle, Manager};

use crate::app::events::{emit_notice, emit_toast};
use crate::app::learn_flow::start_watch;
use crate::app::state::{in_force, lock, AppState};
use crate::app::windows::show_toast;
use crate::focus::probe::system_probe;
use crate::output::clipboard::write_private_text;
use crate::output::decide::{decide_handover, handover_text, toast_heading, HandoverPlan};
use crate::output::handover::paste_text;
use crate::types::settings::PasteMethod;
use crate::types::status::{NoticeKind, ToastData, ToastReason};
use crate::util::time::{iso_utc, now_ms};
use crate::types::transcript::Transcript;

/// Hands a finished transcript over: pastes it into an editable field, or offers it in the paste toast.
pub fn hand_over(app: &AppHandle, transcript: &Transcript) {
    hand_over_as(app, transcript, None);
}

/// Hands a finished transcript over with the method given, or the person's paste method when None.
///
/// 2026-12-13 (maintainer): a recording started with the "Type it out" hotkey hands over
/// with `Some(PasteMethod::Type)`, whatever Settings says, for password fields and the like.
pub fn hand_over_as(app: &AppHandle, transcript: &Transcript, method: Option<PasteMethod>) {
    let state = app.state::<Arc<AppState>>();
    let settings = in_force(&state);
    // Checked at compile, 2026-12-12 (builds against tauri 2.13 and its plugins): calling the trait's methods on Box<dyn FocusProbe> may need the trait in scope.
    let probe = system_probe();
    let kind = probe.focus_kind();
    let permitted = probe.permitted();
    let method = method.unwrap_or(settings.paste_method);
    // A typed hand-over is asked for on purpose, password fields included, so it is not turned
    // into the password toast; every other check still applies.
    let plan = match (method, decide_handover(settings.auto_paste, kind, permitted)) {
        (PasteMethod::Type, HandoverPlan::Toast(ToastReason::Password)) if permitted => HandoverPlan::Paste,
        (_, plan) => plan,
    };
    trace(&format!("hand over: field {kind:?}, trusted {permitted}, method {method:?}, plan {plan:?}"));
    let text = handover_text(transcript);
    match plan {
        HandoverPlan::Toast(reason) => show_toast_for(app, transcript, reason),
        HandoverPlan::Paste => {
            match paste_text(&text, method, settings.restore_clipboard) {
                // A paste into an editable field is the only case that starts the watch window.
                Ok(_) => start_watch(app, text),
                Err(message) => {
                    trace(&format!("hand over failed: {message}"));
                    show_toast_for(app, transcript, ToastReason::PasteRefused);
                }
            }
        }
    }
}

/// Writes one line about a hand-over to the app's error output, with a UTC time, for diagnosis.
fn trace(line: &str) {
    eprintln!("{} [handover] {line}", iso_utc(now_ms()));
}

/// Stores and shows the paste toast for a transcript, with the reason in its heading.
pub fn show_toast_for(app: &AppHandle, transcript: &Transcript, reason: ToastReason) {
    let state = app.state::<Arc<AppState>>();
    let text = handover_text(transcript);
    // 2026-12-14 (maintainer): when there is nowhere to paste, or the paste could not be done,
    // the text goes on the clipboard at once, so the person can paste it with no click in the toast.
    // Not for a password field (on purpose) or with auto-paste off (the person chose not to hand over).
    let copied = auto_copies(reason) && write_private_text(&text).is_ok();
    let heading = if copied {
        format!("{}. Copied, ready to paste.", toast_heading(reason))
    } else {
        toast_heading(reason).to_string()
    };
    trace(&format!("toast: {reason:?}, copied {copied}"));
    let data = ToastData {
        transcript_id: transcript.meta.id.clone(),
        text,
        heading,
        reason,
        // 0 means the toast stays until the person chooses.
        hide_after_seconds: in_force(&state).toast_seconds,
    };
    // A new toast replaces the old one.
    *lock(&state.toast) = Some(data.clone());
    emit_toast(app, &data);
    show_toast(app);
}

/// Whether a toast for this reason puts the text on the clipboard by itself.
#[must_use]
pub fn auto_copies(reason: ToastReason) -> bool {
    matches!(reason, ToastReason::NoField | ToastReason::PasteRefused | ToastReason::NoPermission)
}

/// Pastes the latest held transcript at the cursor, with no focus check.
pub fn paste_latest(app: &AppHandle) -> Result<(), String> {
    paste_latest_as(app, None)
}

/// Pastes the latest held transcript with the method given, or the person's paste method when None.
///
/// 2026-12-13 (maintainer: "Paste last fails"). Every caller dropped the error, so a paste
/// that could not be done said nothing. Without the Accessibility permission, or when the paste is
/// refused, the transcript is now offered in the paste toast with the reason, as a new recording is.
pub fn paste_latest_as(app: &AppHandle, method: Option<PasteMethod>) -> Result<(), String> {
    let state = app.state::<Arc<AppState>>();
    let latest = lock(&state.latest).clone();
    let Some(transcript) = latest else {
        none_held(app);
        return Ok(());
    };
    // 2026-12-14 (maintainer): a recording of only fillers is kept but has nothing left to paste.
    if handover_text(&transcript).trim().is_empty() {
        emit_notice(app, NoticeKind::Info, "The last recording had nothing left after tidy, so there is nothing to paste.", None);
        return Ok(());
    }
    let settings = in_force(&state);
    let permitted = system_probe().permitted();
    let method = method.unwrap_or(settings.paste_method);
    trace(&format!("paste last: trusted {permitted}, method {method:?}"));
    if !permitted {
        show_toast_for(app, &transcript, ToastReason::NoPermission);
        return Err(toast_heading(ToastReason::NoPermission).to_string());
    }
    match paste_text(&handover_text(&transcript), method, settings.restore_clipboard) {
        Ok(_) => Ok(()),
        Err(message) => {
            trace(&format!("paste last failed: {message}"));
            show_toast_for(app, &transcript, ToastReason::PasteRefused);
            Err(message)
        }
    }
}

/// Copies the latest held transcript's hand-over text to the clipboard, marked private.
pub fn copy_latest(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<Arc<AppState>>();
    let latest = lock(&state.latest).clone();
    match latest {
        Some(transcript) => write_private_text(&handover_text(&transcript)),
        None => {
            none_held(app);
            Ok(())
        }
    }
}

/// Shows the notice for paste last or copy last with nothing held.
fn none_held(app: &AppHandle) {
    // CHOICE: the notice is Info, not Problem, because nothing has gone wrong.
    emit_notice(app, NoticeKind::Info, "No transcript to paste.", None);
}
