// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/shutdown.rs
//! Lets go of the loaded speech model before the app exits.

// 2026-12-13 (added). ggml's Metal code checks at process exit
// that no model still holds graphics memory, and aborts the app if one does: every quit was reported
// by macOS as "Echo Voice quit unexpectedly". So the speech model is dropped while the app is still
// running. A recording in progress is cancelled first, and given up to 2 s to hand the model back.

use std::sync::Arc;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

use crate::app::recorder::{cancel_recording, is_listening};
use crate::app::state::{lock, AppState};

/// How long a cancelled recording may take to hand the speech model back.
const RECORDING_WAIT: Duration = Duration::from_secs(2);

/// Drops the speech model; called once, as the app exits.
pub fn release_models(app: &AppHandle) {
    let Some(state) = app.try_state::<Arc<AppState>>() else {
        return;
    };
    let state = state.inner().clone();
    if is_listening(app) {
        cancel_recording(app);
    }
    let started = Instant::now();
    while lock(&state.recorder).is_some() && started.elapsed() < RECORDING_WAIT {
        std::thread::sleep(Duration::from_millis(20));
    }
    let engine = lock(&state.engine).take();
    drop(engine);
}
