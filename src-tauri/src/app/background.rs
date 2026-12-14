// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/background.rs
//! Runs the retention sweep and the policy re-read on one background thread.

use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Manager};

use crate::app::events::{emit_notice, emit_status};
use crate::app::settings_flow::reload_policy;
use crate::app::state::{in_force, lock, AppState};
use crate::store::retention::{is_expired, sweep_interval_ms};
use crate::store::sweeper::sweep;
use crate::types::status::NoticeKind;
use crate::util::time::now_ms;

// How often the organisation policy is read again, in milliseconds.
const POLICY_RELOAD_MS: i64 = 5 * 60 * 1_000;

// How long a discarded transcript is kept in memory for Undo, in milliseconds.
const DISCARD_KEEP_MS: i64 = 5_000;

/// Deletes every expired transcript and pair now, and returns how many transcripts were deleted.
pub fn run_sweep(app: &AppHandle) -> u32 {
    let state = app.state::<Arc<AppState>>().inner().clone();
    let now = now_ms();
    let retention = in_force(&state).retention_minutes;
    let index = lock(&state.index).clone();
    let pairs = lock(&state.pairs).clone();
    let result = match sweep(&state.paths, &index, &pairs, retention, now) {
        Ok(result) => result,
        Err(message) => {
            // CHOICE: a sweep that fails is shown as a Problem notice and counts as nothing deleted.
            emit_notice(app, NoticeKind::Problem, &message, None);
            return 0;
        }
    };
    *lock(&state.index) = result.index;
    *lock(&state.pairs) = result.pairs;
    {
        let mut latest = lock(&state.latest);
        if let Some(transcript) = latest.as_ref() {
            if is_expired(&transcript.meta, now, retention) {
                *latest = None;
            }
        }
    }
    {
        let mut discarded = lock(&state.discarded);
        if let Some((_, discarded_at)) = discarded.as_ref() {
            // CHOICE: "older than 5 s" is read as more than 5,000 ms since the discard.
            if now - *discarded_at > DISCARD_KEEP_MS {
                *discarded = None;
            }
        }
    }
    if result.deleted > 0 {
        emit_status(app);
    }
    result.deleted
}

/// Starts the one background thread: the sweep now and then on the retention's interval, and the policy re-read every five minutes, with a one-second sleep between checks.
pub fn start_background(app: AppHandle) {
    let _ = std::thread::spawn(move || {
        let state = app.state::<Arc<AppState>>().inner().clone();
        let mut next_sweep_ms = now_ms();
        // CHOICE: the policy was already read at start, so the first re-read here is five minutes in.
        let mut next_policy_ms = now_ms() + POLICY_RELOAD_MS;
        loop {
            let now = now_ms();
            if now >= next_sweep_ms {
                run_sweep(&app);
                let retention = in_force(&state).retention_minutes;
                next_sweep_ms = now + sweep_interval_ms(retention) as i64;
            }
            if now >= next_policy_ms {
                reload_policy(&app);
                next_policy_ms = now + POLICY_RELOAD_MS;
            }
            std::thread::sleep(Duration::from_millis(1_000));
        }
    });
}
