// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/hotkeys/press.rs
//! Tracks toggle-key presses so a tap toggles listening and a hold can stop it.

/// What the recorder should do after a key press or release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressAction {
    Start,
    Stop,
    Nothing,
}

/// The state of one toggle or stop key between its press and release.
pub struct PressTracker {
    down: bool,
    pressed_ms: i64,
    started_listening: bool,
}

impl PressTracker {
    /// Makes a tracker with no key held down.
    pub fn new() -> PressTracker {
        PressTracker {
            down: false,
            pressed_ms: 0,
            started_listening: false,
        }
    }

    /// Handles a new key press, ignoring repeats while the key is already down.
    pub fn on_press(
        &mut self,
        now_ms: i64,
        listening: bool,
        separate_stop: bool,
    ) -> PressAction {
        if self.down {
            return PressAction::Nothing;
        }
        self.down = true;
        self.pressed_ms = now_ms;
        self.started_listening = !listening && !separate_stop;
        if listening {
            PressAction::Stop
        } else {
            PressAction::Start
        }
    }

    /// Handles a key release, stopping a push-to-talk recording after the hold time.
    pub fn on_release(
        &mut self,
        now_ms: i64,
        hold_ms: u32,
        separate_stop: bool,
    ) -> PressAction {
        if !self.down {
            return PressAction::Nothing;
        }
        let held_ms = now_ms.saturating_sub(self.pressed_ms);
        let stop = self.started_listening
            && !separate_stop
            && held_ms >= i64::from(hold_ms);
        self.down = false;
        self.started_listening = false;
        if stop {
            PressAction::Stop
        } else {
            PressAction::Nothing
        }
    }
}
