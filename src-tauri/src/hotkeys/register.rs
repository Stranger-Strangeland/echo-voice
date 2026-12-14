// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/hotkeys/register.rs
//! Registers the global shortcuts and turns their press and release events into recording actions.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::app::handover_flow::paste_latest;
use crate::app::recorder::{cancel_recording, is_listening, start_recording, stop_recording};
use crate::app::state::{in_force, lock, AppState};
use crate::hotkeys::chord::Chord;
use crate::hotkeys::modifier_monitor::set_chords;
use crate::hotkeys::parse::{
    chords_supported, is_chord, registration_failed_message, tauri_accelerator, CHORDS_MAC_ONLY,
};
use crate::hotkeys::press::PressAction;
use crate::hotkeys::wayland::{bind_portal, is_wayland};
use crate::types::settings::Hotkeys;
use crate::util::time::now_ms;

const KEY_IN_USE: &str = "macOS or another app already uses this shortcut. Choose another shortcut.";
const NOT_UNDERSTOOD: &str = "This system does not understand that shortcut. Choose another shortcut.";

/// The hotkeys that registered in full the last time, so a failed change puts them back.
static LAST_GOOD: Mutex<Option<Hotkeys>> = Mutex::new(None);

/// The recording or hand-over action attached to a global shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyRole {
    Toggle,
    Stop,
    PasteLast,
    Cancel,
    /// 2026-12-13 (maintainer): starts and stops like Toggle, and the text is typed out.
    TypeOut,
}

fn matches(shortcut: &Shortcut, configured: &str) -> bool {
    match tauri_accelerator(configured).parse::<Shortcut>() {
        Ok(parsed) => parsed == *shortcut,
        Err(_) => false,
    }
}

fn role_for(app: &AppHandle, shortcut: &Shortcut) -> Option<KeyRole> {
    let state = app.state::<Arc<AppState>>();
    let settings = in_force(&state);
    let hotkeys = settings.hotkeys;
    if matches(shortcut, &hotkeys.toggle) {
        return Some(KeyRole::Toggle);
    }
    if hotkeys.stop.as_deref().is_some_and(|key| matches(shortcut, key)) {
        return Some(KeyRole::Stop);
    }
    if matches(shortcut, &hotkeys.paste_last) {
        return Some(KeyRole::PasteLast);
    }
    if matches(shortcut, &hotkeys.type_out) {
        return Some(KeyRole::TypeOut);
    }
    if matches(shortcut, "Escape") {
        return Some(KeyRole::Cancel);
    }
    None
}

/// Builds the global-shortcut plugin and dispatches each event by the shortcuts in force.
pub fn shortcut_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, shortcut, event| {
            if let Some(role) = role_for(app, shortcut) {
                let pressed = event.state() == ShortcutState::Pressed;
                handle_key(app, role, pressed);
            }
        })
        .build()
}

/// Applies one shortcut press or release to the recorder or the latest transcript.
pub fn handle_key(app: &AppHandle, role: KeyRole, pressed: bool) {
    match role {
        KeyRole::Toggle | KeyRole::Stop | KeyRole::TypeOut => {
            let state = app.state::<Arc<AppState>>();
            let settings = in_force(&state);
            let separate_stop = settings.hotkeys.stop.is_some() || role == KeyRole::Stop;
            let listening = is_listening(app);
            let action = {
                let mut tracker = lock(&state.press); // The tracker lives in AppState::press (state.rs).
                if pressed {
                    tracker.on_press(now_ms(), listening, separate_stop)
                } else {
                    tracker.on_release(now_ms(), settings.hotkeys.hold_ms, separate_stop)
                }
            };
            match action {
                PressAction::Start => {
                    // 2026-12-13 (maintainer): remember which key started the recording, so a
                    // recording started with "Type it out" hands over by typing. start_recording reads it.
                    state.type_out_request.store(role == KeyRole::TypeOut, Ordering::SeqCst);
                    let _ = start_recording(app);
                }
                PressAction::Stop => stop_recording(app),
                PressAction::Nothing => {}
            }
        }
        KeyRole::PasteLast if pressed => {
            let _ = paste_latest(app);
        }
        KeyRole::Cancel if pressed => cancel_recording(app),
        KeyRole::PasteLast | KeyRole::Cancel => {}
    }
}

fn register_one(app: &AppHandle, configured: &str) -> Result<(), String> {
    let shortcut = tauri_accelerator(configured)
        .parse::<Shortcut>()
        .map_err(|_| NOT_UNDERSTOOD.to_string())?;
    // 2026-12-13 (maintainer): a refusal says why. The system's table names the owner when it is a known one.
    app.global_shortcut()
        .register(shortcut)
        .map_err(|_| registration_failed_message(configured))
}

/// The shortcut fields with the role each one has.
fn roles(hotkeys: &Hotkeys) -> Vec<(KeyRole, &str)> {
    let mut list = vec![(KeyRole::Toggle, hotkeys.toggle.as_str())];
    if let Some(stop) = &hotkeys.stop {
        list.push((KeyRole::Stop, stop.as_str()));
    }
    list.push((KeyRole::PasteLast, hotkeys.paste_last.as_str()));
    list.push((KeyRole::TypeOut, hotkeys.type_out.as_str()));
    list
}

fn register_all(app: &AppHandle, hotkeys: &Hotkeys) -> Result<(), String> {
    let chords_wanted = roles(hotkeys).iter().any(|(_, text)| is_chord(text));
    if is_wayland() {
        // The portal binds key shortcuts only, so a chord cannot be bound there.
        if chords_wanted {
            return Err(CHORDS_MAC_ONLY.to_string());
        }
        return bind_portal(app, hotkeys);
    }
    app.global_shortcut()
        .unregister_all()
        .map_err(|_| KEY_IN_USE.to_string())?;
    let mut chords: Vec<(Chord, KeyRole)> = Vec::new();
    for (role, text) in roles(hotkeys) {
        if is_chord(text) {
            // Modifier-only shortcuts cannot be registered with the system: a monitor watches for them.
            if !chords_supported() {
                return Err(CHORDS_MAC_ONLY.to_string());
            }
            let chord = Chord::from_shortcut(text).ok_or_else(|| NOT_UNDERSTOOD.to_string())?;
            chords.push((chord, role));
        } else {
            register_one(app, text)?;
        }
    }
    set_chords(app, chords)
}

/// Replaces the registered toggle, optional stop, paste-last and type-out shortcuts, and the modifier-only ones.
///
/// If the new set cannot all be registered, the set that worked before is put back, so a refused
/// shortcut never leaves the person with no hotkeys at all.
pub fn register_hotkeys(app: &AppHandle, hotkeys: &Hotkeys) -> Result<(), String> {
    let result = register_all(app, hotkeys);
    let mut last_good = LAST_GOOD.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    match result {
        Ok(()) => {
            *last_good = Some(hotkeys.clone());
            Ok(())
        }
        Err(message) => {
            if let Some(previous) = last_good.clone() {
                if previous != *hotkeys {
                    let _ = register_all(app, &previous);
                }
            }
            Err(message)
        }
    }
}

/// Registers Escape while listening and unregisters it when the recording ends.
pub fn set_escape(app: &AppHandle, on: bool) -> Result<(), String> {
    if is_wayland() {
        return Ok(()); // CHOICE: the Wayland portal binds only the three configured keys.
    }
    let shortcut = "Escape"
        .parse::<Shortcut>()
        .map_err(|_| KEY_IN_USE.to_string())?;
    if on {
        app.global_shortcut()
            .register(shortcut)
            .map_err(|_| KEY_IN_USE.to_string())
    } else {
        app.global_shortcut()
            .unregister(shortcut)
            .map_err(|_| KEY_IN_USE.to_string())
    }
}
