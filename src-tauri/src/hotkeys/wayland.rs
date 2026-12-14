// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/hotkeys/wayland.rs
//! Binds Echo Voice's global hotkeys through the desktop portal on Wayland.

use crate::hotkeys::register::{handle_key, KeyRole};
use crate::types::settings::Hotkeys;
#[cfg(target_os = "linux")]
use ashpd::desktop::global_shortcuts::{BindShortcutsOptions, GlobalShortcuts, NewShortcut};
#[cfg(target_os = "linux")]
use ashpd::desktop::CreateSessionOptions;
// CHOICE: ashpd 0.14.3 does not re-export `futures_util`, and the crate's Cargo.toml has no
// direct futures dependency. The portal's streams implement `futures_core::Stream`, which the
// zbus used by atspi (the same futures-core 0.3.34 in Cargo.lock) exposes in its `export`
// module; `next_item` below stands in for `StreamExt::next`.
#[cfg(target_os = "linux")]
use atspi::zbus::export::futures_core::Stream;

/// The next item of a pinned stream, or None when it has ended (what `StreamExt::next` gives).
#[cfg(target_os = "linux")]
async fn next_item<S: Stream + Unpin>(stream: &mut S) -> Option<S::Item> {
    std::future::poll_fn(|cx| std::pin::Pin::new(&mut *stream).poll_next(cx)).await
}

#[cfg(target_os = "linux")]
const PORTAL_MESSAGE: &str = "This desktop does not let apps set global keys. Bind the command `echo-voice toggle` in your desktop's keyboard settings.";

/// Reports whether the current Linux session is running under Wayland.
#[cfg(target_os = "linux")]
pub fn is_wayland() -> bool {
    matches!(std::env::var("XDG_SESSION_TYPE").as_deref(), Ok("wayland"))
}

/// Reports whether the current session is running under Wayland.
#[cfg(not(target_os = "linux"))]
pub fn is_wayland() -> bool {
    false
}

#[cfg(target_os = "linux")]
fn portal_trigger(shortcut: &str) -> String {
    // CHOICE: The portal uses GTK-style modifier names, lower-case letters and "space", and the
    // XKB names for the other named keys (Return, BackSpace, Escape, Tab, Up and so on).
    shortcut
        .split('+')
        .map(|part| match part {
            "Control" => "CTRL".to_string(),
            "Alt" => "ALT".to_string(),
            "Shift" => "SHIFT".to_string(),
            "Super" => "SUPER".to_string(),
            key if key.starts_with('F') && key[1..].chars().all(|c| c.is_ascii_digit()) => {
                key.to_string()
            }
            "Enter" => "Return".to_string(),
            "Backspace" => "BackSpace".to_string(),
            "Escape" | "Tab" | "Up" | "Down" | "Left" | "Right" => part.to_string(),
            key => key.to_lowercase(),
        })
        .collect::<Vec<_>>()
        .join("+")
}

#[cfg(target_os = "linux")]
fn role_for(id: &str, has_stop: bool) -> Option<KeyRole> {
    match id {
        "toggle" => Some(KeyRole::Toggle),
        "stop" if has_stop => Some(KeyRole::Stop),
        "paste-last" => Some(KeyRole::PasteLast),
        "type-out" => Some(KeyRole::TypeOut),
        _ => None,
    }
}

/// Binds the configured hotkeys through the GlobalShortcuts portal on Linux.
#[cfg(target_os = "linux")]
pub fn bind_portal(app: &tauri::AppHandle, hotkeys: &Hotkeys) -> Result<(), String> {
    let app = app.clone();
    let hotkeys = hotkeys.clone();
    // CHOICE: A channel reports portal setup failures while the task keeps listening.
    let (ready_tx, ready_rx) = std::sync::mpsc::channel();

    tauri::async_runtime::spawn(async move {
        let setup = async {
            let fail = |_| PORTAL_MESSAGE.to_string();
            let portal = GlobalShortcuts::new().await.map_err(fail)?;
            let session = portal
                .create_session(CreateSessionOptions::default())
                .await
                .map_err(fail)?;

            // CHOICE: Portal descriptions follow the tray menu's wording.
            let mut shortcuts = vec![
                NewShortcut::new("toggle", "Start or stop listening")
                    .preferred_trigger(portal_trigger(&hotkeys.toggle).as_str()),
                NewShortcut::new("paste-last", "Paste last")
                    .preferred_trigger(portal_trigger(&hotkeys.paste_last).as_str()),
                NewShortcut::new("type-out", "Start or stop listening and type the text out")
                    .preferred_trigger(portal_trigger(&hotkeys.type_out).as_str()),
            ];
            if let Some(stop) = &hotkeys.stop {
                shortcuts.push(
                    NewShortcut::new("stop", "Stop listening")
                        .preferred_trigger(portal_trigger(stop).as_str()),
                );
            }
            // The streams are opened before the bind, so no press is missed once it succeeds.
            let activated = Box::pin(portal.receive_activated().await.map_err(fail)?);
            let deactivated = Box::pin(portal.receive_deactivated().await.map_err(fail)?);
            // The request has its answer by the time it returns; `response()` says whether the
            // desktop accepted the bind (a refusal is an error).
            let bound = portal
                .bind_shortcuts(&session, &shortcuts, None, BindShortcutsOptions::default())
                .await
                .map_err(fail)?;
            bound.response().map_err(fail)?;
            Ok((portal, session, activated, deactivated))
        };

        let (portal, session, mut activated, mut deactivated) = match setup.await {
            Ok(parts) => parts,
            Err(message) => {
                let _ = ready_tx.send(Err(message));
                return;
            }
        };
        if ready_tx.send(Ok(())).is_err() {
            return;
        }

        let has_stop = hotkeys.stop.is_some();
        let released_app = app.clone();
        tauri::async_runtime::spawn(async move {
            // Keep the portal and session alive for as long as events are received.
            let _portal = portal;
            let _session = session;
            while let Some(event) = next_item(&mut deactivated).await {
                if let Some(role) = role_for(event.shortcut_id(), has_stop) {
                    handle_key(&released_app, role, false);
                }
            }
        });

        while let Some(event) = next_item(&mut activated).await {
            if let Some(role) = role_for(event.shortcut_id(), has_stop) {
                handle_key(&app, role, true);
            }
        }
    });

    ready_rx.recv().map_err(|_| PORTAL_MESSAGE.to_string())?
}

/// Does nothing on systems where the Wayland portal is not used.
#[cfg(not(target_os = "linux"))]
pub fn bind_portal(_app: &tauri::AppHandle, _hotkeys: &Hotkeys) -> Result<(), String> {
    Ok(())
}
