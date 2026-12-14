// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/app_nap.rs
//! Keeps macOS from putting Echo Voice to sleep (App Nap) while it waits for its hotkeys.
//!
//! 2026-12-14 (maintainer's test): after Echo Voice had sat idle with its window hidden, the
//! first press of a hotkey or Paste last was missed or late. A hidden app is an App Nap candidate:
//! macOS slows its timers and event handling until something wakes it. Echo Voice holds one
//! user-initiated activity for its whole life (the system may still sleep when idle), and its
//! Info.plist also carries LSAppNapIsDisabled.

/// Starts the activity once; the token is kept for the life of the process.
#[cfg(target_os = "macos")]
pub fn keep_out_of_app_nap() {
    use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};
    let info = NSProcessInfo::processInfo();
    let reason = NSString::from_str("Echo Voice waits for its hotkeys");
    let token = info.beginActivityWithOptions_reason(
        NSActivityOptions::UserInitiatedAllowingIdleSystemSleep,
        &reason,
    );
    // Never ended: the activity lasts until the app quits.
    std::mem::forget(token);
}

/// Other systems have no App Nap.
#[cfg(not(target_os = "macos"))]
pub fn keep_out_of_app_nap() {}
