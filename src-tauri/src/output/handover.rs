// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/output/handover.rs
//! Puts the finished text where the person is typing, by paste or by typing it out.

use crate::output::clipboard::{may_read_clipboard, read_clipboard_text, write_plain_text, write_private_text};
use crate::output::keys::{send_paste_keystroke, type_text};
use crate::types::settings::PasteMethod;
use crate::types::transcript::Handover;
use std::thread;
use std::time::Duration;

/// The wait between putting the text on the clipboard and sending the paste keystroke.
// CHOICE: the design fixes 60 ms; named here so the two waits read plainly.
const PASTE_WAIT_MS: u64 = 60;

/// The wait after the paste keystroke before the old clipboard is put back.
// CHOICE: the design fixes 1,000 ms; named here so the restore thread reads plainly.
const RESTORE_WAIT_MS: u64 = 1_000;

/// Hands the text over by paste or by typing it out.
///
/// Paste: the old clipboard text is read, the text is written with the history
/// markers, the paste keystroke is sent, and the old text is put back on a short
/// thread after 1,000 ms, so this call returns at once. A clipboard that held no
/// text is left with the transcript. Type it out: the text is sent as keystrokes
/// and the clipboard is left alone.
pub fn paste_text(text: &str, method: PasteMethod, restore: bool) -> Result<Handover, String> {
    match method {
        PasteMethod::Type => {
            type_text(text)?;
            Ok(Handover::Typed)
        }
        PasteMethod::Paste => {
            // 2026-12-13 (maintainer's paste test): on macOS 26 a program that reads the
            // clipboard is met with an Allow/Deny dialog unless the person set "Always Allow".
            // Reading the old text for the restore is the only read here, so it is skipped
            // when reading would raise the dialog; writing and the paste keystroke raise none.
            let restore = restore && may_read_clipboard();
            let old = if restore { read_clipboard_text() } else { None };
            write_private_text(text)?;
            thread::sleep(Duration::from_millis(PASTE_WAIT_MS));
            send_paste_keystroke()?;
            if restore {
                let held = text.to_string();
                let old_text = old;
                // CHOICE: the restore thread is detached and short lived; it holds
                // only the two texts and nothing from the caller.
                thread::spawn(move || {
                    thread::sleep(Duration::from_millis(RESTORE_WAIT_MS));
                    // Put the old text back only when the clipboard still holds the
                    // transcript; a clipboard that held no text is left with it.
                    if old_text.is_some() && read_clipboard_text().as_deref() == Some(held.as_str())
                    {
                        // Design note: a failure to restore is silent, as the design gives
                        // no message for it; the transcript is already pasted.
                        let _ = write_plain_text(old_text.as_deref().unwrap_or(""));
                    }
                });
            }
            Ok(Handover::Pasted)
        }
    }
}
