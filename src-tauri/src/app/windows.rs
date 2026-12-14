// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/windows.rs
//! Creates and places the app's three windows: the main window, the recording pill and the paste toast.

use std::sync::Mutex;

use tauri::{AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};
use crate::types::settings::PillPlace;

/// The main window's label.
pub const MAIN: &str = "main";
/// The recording pill's label.
pub const PILL: &str = "pill";
/// The paste toast's label.
pub const TOAST: &str = "toast";

// CHOICE: the pill and toast sizes, in logical pixels.
// 2026-12-14 (maintainer): the pill holds only a point, a waveform and an X now.
const PILL_W: f64 = 240.0;
const PILL_H: f64 = 52.0;
const TOAST_W_CLOSED: f64 = 360.0;
const TOAST_W_OPEN: f64 = 420.0;
// 2026-12-13 (maintainer): the toast was clipped, with a scroll bar and half a Copy button, on macOS 26.
// The toast page now measures its own card and asks for that height (`fit_toast`), so these heights are only
// the starting guesses (a card with a one-line heading, a preview line and one row of buttons is about 130
// logical pixels; the open panel about 340) and the floor and ceiling of what the page may ask for.
const TOAST_H_START_CLOSED: f64 = 150.0;
const TOAST_H_START_OPEN: f64 = 340.0;
const TOAST_H_MIN: f64 = 96.0;
const TOAST_H_MAX: f64 = 520.0;
// CHOICE: the edge gaps and the pill's offset, in logical pixels.
const PILL_GAP: f64 = 48.0;
const TOAST_GAP: f64 = 16.0;

/// Builds the three windows; the main window is shown when `show_main` is true, the pill and toast stay hidden.
pub fn create_windows(app: &AppHandle, show_main: bool) -> Result<(), String> {
    let main = WebviewWindowBuilder::new(app, MAIN, WebviewUrl::App("index.html".into()))
        .title("Echo Voice")
        // 2026-12-14 (maintainer): opens 400 wide, resizable (was 820 x 720 on 2026-12-13, 440 x 600 before).
        .inner_size(400.0, 720.0)
        .min_inner_size(360.0, 480.0)
        .resizable(true)
        .visible(show_main)
        .build()
        .map_err(|e| format!("The main window could not be created: {e}."))?;
    // CHOICE: closing the main window hides it rather than leaving the app.
    // Checked against tauri 2.13: WebviewWindow::on_window_event takes Fn(&WindowEvent) and returns nothing; CloseRequested carries an api with prevent_close().
    let hidden = main.clone();
    let hidden_app = app.clone();
    main.on_window_event(move |event| {
        if let tauri::WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            let _ = hidden.hide();
            let always_in_dock = hidden_app
                .try_state::<std::sync::Arc<crate::app::state::AppState>>()
                .map(|state| crate::app::state::in_force(&state).always_in_dock)
                .unwrap_or(false);
            on_main_hidden(&hidden_app, always_in_dock);
        }
    });
    WebviewWindowBuilder::new(app, PILL, WebviewUrl::App("pill.html".into()))
        .inner_size(PILL_W, PILL_H)
        .decorations(false)
        .transparent(true)
        // 2026-12-14: no system shadow, which drew a square behind the rounded pill;
        // and the first click goes to the page, so the X works without bringing Echo Voice forward.
        // Checked in tauri 2.13 webview_window.rs: `shadow(bool)` and `accept_first_mouse(bool)`.
        .shadow(false)
        .accept_first_mouse(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()
        .map_err(|e| format!("The recording pill could not be created: {e}."))?;
    WebviewWindowBuilder::new(app, TOAST, WebviewUrl::App("toast.html".into()))
        .inner_size(TOAST_W_CLOSED, TOAST_H_START_CLOSED)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()
        .map_err(|e| format!("The paste toast could not be created: {e}."))?;
    Ok(())
}

/// Shows and focuses the main window; on macOS the Dock icon comes back.
pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.show();
        let _ = window.set_focus();
    }
    #[cfg(target_os = "macos")]
    {
        // Checked against tauri 2.13: AppHandle::set_activation_policy exists on macOS only.
        let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    }
}

/// On macOS hides the Dock icon again unless the person chose to keep it.
pub fn on_main_hidden(app: &AppHandle, always_in_dock: bool) {
    #[cfg(target_os = "macos")]
    {
        if !always_in_dock {
            // Checked against tauri 2.13: AppHandle::set_activation_policy exists on macOS only.
            let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (app, always_in_dock);
    }
}

/// The work area of the monitor with the pointer, else the main monitor, as (x, y, width, height) in logical pixels.
fn work_area(app: &AppHandle) -> Option<(f64, f64, f64, f64)> {
    // Checked against tauri 2.13: AppHandle has cursor_position() (physical) and monitor_from_point(x, y), both returning Result.
    let monitor = app
        .cursor_position()
        .ok()
        .and_then(|point| app.monitor_from_point(point.x, point.y).ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten());
    let monitor = monitor?;
    // Checked against tauri 2.13: Monitor::work_area() returns &PhysicalRect, not an Option.
    let area = monitor.work_area();
    let scale = monitor.scale_factor();
    Some((
        area.position.x as f64 / scale,
        area.position.y as f64 / scale,
        area.size.width as f64 / scale,
        area.size.height as f64 / scale,
    ))
}

/// Shows the pill on the monitor with the pointer, placed as the setting says; nothing when the place is Off; never focused.
pub fn show_pill(app: &AppHandle, place: PillPlace) {
    if place == PillPlace::Off {
        return;
    }
    let Some(window) = app.get_webview_window(PILL) else {
        return;
    };
    if let Some((x, y, w, h)) = work_area(app) {
        let px = x + (w - PILL_W) / 2.0;
        let py = match place {
            PillPlace::Bottom => y + h - PILL_H - PILL_GAP,
            PillPlace::Top => y + PILL_GAP,
            PillPlace::Off => py_unused(),
        };
        // Checked against tauri 2.13: set_position takes any Into<Position>; a PhysicalPosition is given after scaling here.
        let scale = window.scale_factor().unwrap_or(1.0);
        let _ = window.set_position(PhysicalPosition::new(
            (px * scale) as i32,
            (py * scale) as i32,
        ));
    }
    let _ = window.set_focusable(false);
    let _ = window.show();
}

// CHOICE: a small helper so the match above stays total without a panic.
fn py_unused() -> f64 {
    0.0
}

/// Hides the recording pill.
pub fn hide_pill(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(PILL) {
        let _ = window.hide();
    }
}

/// The toast's current size in logical pixels, (width, height): what the page last asked for, or the starting size.
static TOAST_SIZE: Mutex<(f64, f64)> = Mutex::new((TOAST_W_CLOSED, TOAST_H_START_CLOSED));

/// Reads the toast's current logical size.
fn toast_size() -> (f64, f64) {
    *TOAST_SIZE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Shows the toast at the closed width and the last height its page asked for, placed as the setting says, without taking focus.
pub fn show_toast(app: &AppHandle) {
    let Some(window) = app.get_webview_window(TOAST) else {
        return;
    };
    // A new toast always starts closed; the page asks for the right height as soon as it has drawn the text.
    let (_, h) = toast_size();
    apply_toast_size(app, &window, TOAST_W_CLOSED, h);
    let _ = window.set_focusable(false);
    let _ = window.show();
}

/// Sets the toast's size in logical pixels, keeping its corner, and remembers it.
fn apply_toast_size(app: &AppHandle, window: &tauri::WebviewWindow, w: f64, h: f64) {
    *TOAST_SIZE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = (w, h);
    place_toast(app, window, w, h);
    // Checked in tauri 2.13: WebviewWindow::set_size takes any Into<Size>, and dpi 0.1.2 has `impl From<LogicalSize<P>> for Size`,
    // so the logical size is scaled by the window's own monitor and is right on HiDPI.
    let _ = window.set_size(tauri::LogicalSize::new(w, h));
}

/// Places the toast so its corner stays put while the size changes: bottom right on Windows and Linux, top right on macOS.
fn place_toast(app: &AppHandle, window: &tauri::WebviewWindow, w: f64, h: f64) {
    let Some((x, y, aw, ah)) = work_area(app) else {
        return;
    };
    let scale = window.scale_factor().unwrap_or(1.0);
    let (px, py) = if cfg!(target_os = "macos") {
        (x + aw - w - TOAST_GAP, y + TOAST_GAP)
    } else {
        (x + aw - w - TOAST_GAP, y + ah - h - TOAST_GAP)
    };
    // Checked against tauri 2.13: set_position takes any Into<Position>; a PhysicalPosition is given after scaling here.
    let _ = window.set_position(PhysicalPosition::new(
        (px * scale) as i32,
        (py * scale) as i32,
    ));
}

/// Changes the toast between the closed and open widths, keeping its corner; open makes it focusable and focuses it.
/// The height stays what the page last asked for (or a starting guess) until the page measures its new card.
pub fn size_toast(app: &AppHandle, open: bool) {
    let Some(window) = app.get_webview_window(TOAST) else {
        return;
    };
    let (_, h) = toast_size();
    let (w, h) = if open {
        (TOAST_W_OPEN, h.max(TOAST_H_START_OPEN))
    } else {
        (TOAST_W_CLOSED, h)
    };
    apply_toast_size(app, &window, w, h);
    // Checked against tauri 2.13: WebviewWindow::set_focusable(bool) exists.
    let _ = window.set_focusable(open);
    if open {
        let _ = window.set_focus();
    }
}

/// Makes the toast exactly as tall as its page's card, within the floor and ceiling; the width and the corner stay.
/// Called by the page whenever the card's height changes (text, heading wrap, buttons wrapping, text size).
pub fn fit_toast(app: &AppHandle, height: f64) {
    let Some(window) = app.get_webview_window(TOAST) else {
        return;
    };
    if !height.is_finite() {
        return;
    }
    // A fraction of a pixel up, so a card of 128.4 logical pixels is not cut a line short on a 2x screen.
    let h = height.ceil().clamp(TOAST_H_MIN, TOAST_H_MAX);
    let (w, old_h) = toast_size();
    if (h - old_h).abs() < 0.5 {
        return;
    }
    apply_toast_size(app, &window, w, h);
}

/// Hides the paste toast.
pub fn hide_toast(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(TOAST) {
        let _ = window.hide();
    }
}
