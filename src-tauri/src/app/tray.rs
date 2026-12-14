// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/tray.rs
//! Builds the Echo Voice tray menu and keeps its icon and items in step with the app.

use crate::app::handover_flow::paste_latest;
use crate::app::recorder::toggle;
use crate::app::settings_flow::save_person_settings;
use crate::app::state::{lock, AppState};
use crate::app::windows::show_main;
use crate::mcp::servers::stop_all;
use crate::output::clipboard::write_private_text;
use crate::types::status::Phase;
use std::sync::Arc;
use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager};

/// Handles to the two tray items that change after the tray is built; Tauri 2.13's TrayIcon cannot hand its menu back.
struct TrayItems {
    toggle: MenuItem<tauri::Wry>,
    pause: CheckMenuItem<tauri::Wry>,
}

// CHOICE: Tray failures use one plain sentence naming the part that failed.
fn tray_error(action: &str, error: impl std::fmt::Display) -> String {
    format!("{action}: {error}.")
}

#[cfg(target_os = "macos")]
fn icon_bytes(phase: Phase) -> &'static [u8] {
    match phase {
        Phase::Ready => include_bytes!("../../icons/tray-ready-template.png"),
        Phase::Listening => include_bytes!("../../icons/tray-listening-template.png"),
        Phase::Working => include_bytes!("../../icons/tray-working-template.png"),
        Phase::NeedsAttention => include_bytes!("../../icons/tray-attention-template.png"),
    }
}

#[cfg(not(target_os = "macos"))]
fn icon_bytes(phase: Phase) -> &'static [u8] {
    match phase {
        Phase::Ready => include_bytes!("../../icons/tray-ready.png"),
        Phase::Listening => include_bytes!("../../icons/tray-listening.png"),
        Phase::Working => include_bytes!("../../icons/tray-working.png"),
        Phase::NeedsAttention => include_bytes!("../../icons/tray-attention.png"),
    }
}

fn tray_icon(phase: Phase) -> Result<tauri::image::Image<'static>, String> {
    tauri::image::Image::from_bytes(icon_bytes(phase))
        .map_err(|error| tray_error("The tray icon could not be loaded", error))
}

fn copy_last(app: &AppHandle) {
    let state = app.state::<Arc<AppState>>();
    let text = {
        let latest = lock(&state.latest);
        latest.as_ref().map(|transcript| {
            transcript
                .tidy_text
                .clone()
                .unwrap_or_else(|| transcript.text.clone())
        })
    };
    if let Some(text) = text {
        let _ = write_private_text(&text);
    }
}

fn pause_learning(app: &AppHandle) {
    let state = app.state::<Arc<AppState>>();
    let mut settings = { lock(&state.settings).clone() };
    settings.learning_paused = !settings.learning_paused;
    let _ = save_person_settings(app, settings);
}

/// Builds the tray icon and its six menu actions.
pub fn build_tray(app: &AppHandle) -> Result<(), String> {
    let menu_error = |error| tray_error("The tray menu could not be made", error);
    let toggle_item = MenuItem::with_id(app, "toggle", "Start listening", true, None::<&str>)
        .map_err(menu_error)?;
    let paste_item = MenuItem::with_id(app, "paste-last", "Paste last", true, None::<&str>)
        .map_err(menu_error)?;
    let copy_item = MenuItem::with_id(app, "copy-last", "Copy last", true, None::<&str>)
        .map_err(menu_error)?;
    let open_item = MenuItem::with_id(app, "open", "Open Echo Voice", true, None::<&str>)
        .map_err(menu_error)?;
    let pause_item = CheckMenuItem::with_id(
        app,
        "pause-learning",
        "Pause learning",
        true,
        false,
        None::<&str>,
    )
    .map_err(menu_error)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)
        .map_err(menu_error)?;
    let menu = Menu::with_items(
        app,
        &[
            &toggle_item,
            &paste_item,
            &copy_item,
            &open_item,
            &pause_item,
            &quit_item,
        ],
    )
    .map_err(menu_error)?;

    app.manage(TrayItems {
        toggle: toggle_item.clone(),
        pause: pause_item.clone(),
    });

    let builder = TrayIconBuilder::with_id("main")
        .tooltip("Echo Voice")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "toggle" => toggle(app),
            "paste-last" => {
                let _ = paste_latest(app);
            }
            "copy-last" => copy_last(app),
            "open" => show_main(app),
            "pause-learning" => pause_learning(app),
            "quit" => {
                let state = app.state::<Arc<AppState>>();
                stop_all(state.inner());
                app.exit(0);
            }
            _ => {}
        });
    // Checked against tauri 2.13: icon_templated(image) sets the icon and marks it a template (macOS); the other systems use icon(image).
    #[cfg(target_os = "macos")]
    let builder = builder.icon_templated(tray_icon(Phase::Ready)?);
    #[cfg(not(target_os = "macos"))]
    let builder = builder.icon(tray_icon(Phase::Ready)?);
    builder
        .build(app)
        .map_err(|error| tray_error("The tray icon could not be made", error))?;
    Ok(())
}

/// Sets the tray icon and listening label for the current phase.
pub fn set_tray_state(app: &AppHandle, phase: Phase) {
    let Some(tray) = app.tray_by_id("main") else {
        return;
    };
    if let Ok(icon) = tray_icon(phase) {
        #[cfg(target_os = "macos")]
        let _ = tray.set_icon_templated(Some(icon));
        #[cfg(not(target_os = "macos"))]
        let _ = tray.set_icon(Some(icon));
    }
    let label = if phase == Phase::Listening {
        "Stop listening"
    } else {
        "Start listening"
    };
    // Checked against tauri 2.13: TrayIcon has no menu() getter, so the item handle is kept in managed state.
    if let Some(items) = app.try_state::<TrayItems>() {
        let _ = items.toggle.set_text(label);
    }
}

/// Sets the tick on the tray's Pause learning item.
pub fn set_pause_tick(app: &AppHandle, paused: bool) {
    // Checked against tauri 2.13: CheckMenuItem::set_checked(bool); the handle comes from managed state.
    if let Some(items) = app.try_state::<TrayItems>() {
        let _ = items.pause.set_checked(paused);
    }
}
