// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/single.rs
//! Handles a second start of Echo Voice by passing its arguments to the running app.

use tauri::AppHandle;

use crate::app::handover_flow::paste_latest;
use crate::app::recorder::toggle;
use crate::app::windows::show_main;

/// Handles a second start of the app: its arguments are passed here and the second process quits.
///
/// "toggle" toggles listening, "paste-last" pastes the latest transcript,
/// and any other arguments, including none, open the main window.
pub fn on_second_instance(app: &AppHandle, args: Vec<String>, cwd: String) {
    // CHOICE: the working directory of the second start is not needed for any action.
    let _ = cwd;

    // CHOICE: arguments are matched case insensitively, and only the first matching
    // argument acts, so a stray extra argument cannot trigger two actions.
    let mut acted = false;
    for arg in args {
        let name = arg.trim().to_ascii_lowercase();
        match name.as_str() {
            "toggle" => {
                toggle(app);
                acted = true;
            }
            "paste-last" => {
                // CHOICE: a paste that cannot be done is reported by paste_latest's own
                // notice, so the error is ignored here.
                let _ = paste_latest(app);
                acted = true;
            }
            _ => {}
        }
        if acted {
            break;
        }
    }

    if !acted {
        show_main(app);
    }
}
