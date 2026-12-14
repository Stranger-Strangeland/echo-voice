// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/hotkeys/modifier_monitor.rs
//! Watches for modifier-only shortcuts (Control+Shift and the like) and turns them into key presses and releases.
//!
//! The global-shortcut plugin cannot register a shortcut with no key. On macOS this file watches the
//! modifier keys with an AppKit event monitor instead, and a worker thread runs the chord tracker.
//!
//! Checked in objc2-app-kit 0.3.2 (NSEvent.rs): `NSEvent::addGlobalMonitorForEventsMatchingMask_handler` is a safe
//! class method that takes an `NSEventMask` and a block, and `addLocalMonitorForEventsMatchingMask_handler`
//! is the same for the app's own events, with a block that returns the event (or null to swallow it).
//! Apple's note on global monitors: key events from other apps arrive only when the app is trusted for
//! Accessibility. That is the permission Echo Voice already asks for, to paste.
//!
//! 2026-12-14 (maintainer): the left and right keys of a modifier are told apart. The event's raw
//! modifier flags carry a bit for each physical key (`chord::raw`), and the event's key code names the key that
//! moved; `chord::held_from_flags` turns both into the keys held.
//! Checked in objc2-app-kit 0.3.2: `NSEvent::keyCode` returns a `c_ushort`, and for a FlagsChanged event it is the
//! virtual key code of the modifier key that moved.
//! Not checked on a real keyboard: a person must try it (see the compile log).

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use tauri::AppHandle;

use crate::app::recorder::{cancel_recording, is_listening};
use crate::hotkeys::chord::{Chord, ChordOutput, ChordTracker, Held};
use crate::hotkeys::parse::CHORDS_MAC_ONLY;
use crate::hotkeys::register::{handle_key, KeyRole};
use crate::util::time::now_ms;

/// What the monitors and the settings code tell the worker thread.
enum Raw {
    Chords(Vec<(Chord, KeyRole)>),
    Flags(Held),
    Key,
}

static WORKER: OnceLock<Mutex<Sender<Raw>>> = OnceLock::new();

fn send(raw: Raw) {
    if let Some(sender) = WORKER.get() {
        let guard = sender.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = guard.send(raw);
    }
}

/// Sets the modifier-only shortcuts in force. An empty list switches them all off.
///
/// On macOS this starts the monitors the first time a chord is wanted. When the Accessibility permission
/// is not granted yet, the monitors start by themselves once it is. Elsewhere any chord is refused.
pub fn set_chords(app: &AppHandle, chords: Vec<(Chord, KeyRole)>) -> Result<(), String> {
    if !cfg!(target_os = "macos") {
        return if chords.is_empty() { Ok(()) } else { Err(CHORDS_MAC_ONLY.to_string()) };
    }
    let wanted = !chords.is_empty();
    let sender = WORKER.get_or_init(|| {
        let (tx, rx) = mpsc::channel();
        let worker_app = app.clone();
        std::thread::spawn(move || run_worker(worker_app, rx));
        Mutex::new(tx)
    });
    let _ = sender.lock().unwrap_or_else(std::sync::PoisonError::into_inner).send(Raw::Chords(chords));
    if wanted {
        ensure_monitors(app);
    }
    Ok(())
}

/// The worker: follows the modifiers, waits out the settle time, and presses or releases the chord's key role.
fn run_worker(app: AppHandle, rx: Receiver<Raw>) {
    let mut tracker: ChordTracker<KeyRole> = ChordTracker::new();
    // The role of the chord whose press started a recording, so a mistake (a key pressed with it) can throw that recording away.
    let mut started: Option<KeyRole> = None;
    loop {
        let wait = match tracker.next_deadline() {
            Some(deadline) => Duration::from_millis((deadline - now_ms()).max(0) as u64),
            None => Duration::from_secs(3600),
        };
        let mut outputs = match rx.recv_timeout(wait) {
            Ok(Raw::Chords(chords)) => tracker.set_chords(chords),
            Ok(Raw::Flags(held)) => tracker.on_flags(now_ms(), held),
            Ok(Raw::Key) => tracker.on_key(),
            Err(RecvTimeoutError::Timeout) => Vec::new(),
            Err(RecvTimeoutError::Disconnected) => return,
        };
        outputs.extend(tracker.tick(now_ms()));
        for output in outputs {
            match output {
                ChordOutput::Press(role) => {
                    let was_listening = is_listening(&app);
                    handle_key(&app, role, true);
                    started = if !was_listening && is_listening(&app) { Some(role) } else { None };
                }
                ChordOutput::Release(role) => {
                    handle_key(&app, role, false);
                    started = None;
                }
                ChordOutput::Cancel(role) => {
                    handle_key(&app, role, false);
                    if started == Some(role) {
                        cancel_recording(&app);
                    }
                    started = None;
                }
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use super::{send, Raw};
    use crate::hotkeys::chord::{held_from_flags, Held, Sides};
    use crate::focus::probe::system_probe;
    use block2::RcBlock;
    use objc2_app_kit::{NSEvent, NSEventMask, NSEventModifierFlags, NSEventType};
    use std::ptr::NonNull;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Mutex;
    use tauri::AppHandle;

    static INSTALLED: AtomicBool = AtomicBool::new(false);
    static WAITING: AtomicBool = AtomicBool::new(false);

    /// What was held after the last modifier change, so a keyboard that does not report the side can be followed.
    static LAST: Mutex<Held> = Mutex::new(Held {
        control: Sides { left: false, right: false },
        alt: Sides { left: false, right: false },
        shift: Sides { left: false, right: false },
        command: Sides { left: false, right: false },
    });

    fn pass_on(event: &NSEvent) {
        let kind = event.r#type();
        if kind == NSEventType::FlagsChanged {
            // `.0` is the raw value, with the device-dependent low bits kept (see chord::raw).
            let flags: NSEventModifierFlags = event.modifierFlags();
            let mut last = LAST.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let held = held_from_flags(flags.0 as u64, event.keyCode(), &last);
            *last = held;
            send(Raw::Flags(held));
        } else if kind == NSEventType::KeyDown {
            send(Raw::Key);
        }
    }

    /// Adds the two monitors on the main thread: one for other apps' events, one for Echo Voice's own window.
    fn install(app: &AppHandle) {
        if INSTALLED.swap(true, Ordering::SeqCst) {
            return;
        }
        let _ = app.run_on_main_thread(|| {
            let mask = NSEventMask::FlagsChanged | NSEventMask::KeyDown;
            let global = RcBlock::new(|event: NonNull<NSEvent>| {
                // SAFETY: AppKit hands the block a live event for the length of the call.
                pass_on(unsafe { event.as_ref() });
            });
            let local = RcBlock::new(|event: NonNull<NSEvent>| -> *mut NSEvent {
                // SAFETY: as above; the event is passed back unchanged so the window still gets it.
                pass_on(unsafe { event.as_ref() });
                event.as_ptr()
            });
            // The monitors live for the rest of the run, so the objects AppKit returns are leaked on purpose.
            let a = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(mask, &global);
            // SAFETY: the block returns the event it was given, a valid pointer.
            let b = unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &local) };
            std::mem::forget(a);
            std::mem::forget(b);
        });
    }

    /// Starts the monitors now when Accessibility is granted, or as soon as it is.
    pub fn ensure(app: &AppHandle) {
        if INSTALLED.load(Ordering::SeqCst) {
            return;
        }
        if system_probe().permitted() {
            install(app);
            return;
        }
        if WAITING.swap(true, Ordering::SeqCst) {
            return;
        }
        let waiting_app = app.clone();
        std::thread::spawn(move || {
            while !system_probe().permitted() {
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
            install(&waiting_app);
            WAITING.store(false, Ordering::SeqCst);
        });
    }
}

#[cfg(target_os = "macos")]
fn ensure_monitors(app: &AppHandle) {
    mac::ensure(app);
}

#[cfg(not(target_os = "macos"))]
fn ensure_monitors(_app: &AppHandle) {}
