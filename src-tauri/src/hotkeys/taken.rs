// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/hotkeys/taken.rs
//! A small table of well-known system shortcuts, so a refusal can say who already uses the shortcut.

/// How sure the table is that the system holds a shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TakenBy {
    /// Held by the system on every normal set-up, so the shortcut is refused before trying it.
    Always,
    /// Held only when the person has switched it on (or by default on some set-ups), so it is only named
    /// when registering the shortcut has failed. Control+Alt+Space, Echo Voice's own default, is in this group.
    Maybe,
}

/// Shortcuts in Echo Voice's own form (Control, Alt, Shift, Super order), with what the system uses each for.
/// The words complete the sentence "macOS already uses <shortcut> to ...".
const MACOS: &[(&str, &str, TakenBy)] = &[
    ("Super+Space", "open Spotlight search", TakenBy::Always),
    ("Alt+Super+Space", "open a Finder search window", TakenBy::Always),
    ("Super+Tab", "switch between open apps", TakenBy::Always),
    ("Shift+Super+Tab", "switch between open apps", TakenBy::Always),
    ("Super+Q", "quit the app in front", TakenBy::Always),
    ("Shift+Super+Q", "log out", TakenBy::Always),
    ("Control+Super+Q", "lock the screen", TakenBy::Always),
    ("Super+H", "hide the app in front", TakenBy::Always),
    ("Alt+Super+H", "hide every other app", TakenBy::Always),
    ("Super+M", "minimise the window in front", TakenBy::Always),
    ("Alt+Super+Escape", "open Force Quit", TakenBy::Always),
    ("Shift+Super+3", "take a screenshot", TakenBy::Always),
    ("Shift+Super+4", "take a screenshot of an area", TakenBy::Always),
    ("Shift+Super+5", "open the screenshot tools", TakenBy::Always),
    ("Control+Super+Space", "open the emoji and symbols picker", TakenBy::Maybe),
    ("Control+Space", "switch to the previous input source (keyboard layout)", TakenBy::Maybe),
    ("Control+Alt+Space", "switch to the next input source (keyboard layout)", TakenBy::Maybe),
    ("Control+Up", "open Mission Control", TakenBy::Maybe),
    ("Control+Down", "show the windows of the app in front", TakenBy::Maybe),
    ("Control+Left", "move one space to the left", TakenBy::Maybe),
    ("Control+Right", "move one space to the right", TakenBy::Maybe),
];

const WINDOWS: &[(&str, &str, TakenBy)] = &[
    ("Alt+Tab", "switch between open apps", TakenBy::Always),
    ("Control+Alt+Tab", "switch between open apps", TakenBy::Always),
    ("Alt+F4", "close the window in front", TakenBy::Always),
    ("Super+L", "lock the computer", TakenBy::Always),
    ("Super+D", "show the desktop", TakenBy::Always),
    ("Super+Tab", "open Task View", TakenBy::Always),
    ("Super+Space", "switch the input language", TakenBy::Maybe),
];

const LINUX: &[(&str, &str, TakenBy)] = &[
    ("Alt+Tab", "switch between open windows", TakenBy::Always),
    ("Alt+F4", "close the window in front", TakenBy::Always),
    ("Super+L", "lock the screen", TakenBy::Maybe),
    ("Super+Space", "switch the keyboard layout", TakenBy::Maybe),
];

/// What the system uses a shortcut for, when the table knows it.
///
/// `wanted` is the least sure group to include: `Always` finds only the shortcuts that are always held,
/// `Maybe` finds those and the sometimes-held ones. `system` is "macos", "windows" or "linux".
pub fn system_owner(shortcut: &str, system: &str, wanted: TakenBy) -> Option<&'static str> {
    let table = match system {
        "macos" => MACOS,
        "windows" => WINDOWS,
        _ => LINUX,
    };
    table
        .iter()
        .find(|(name, _, how_sure)| {
            *name == shortcut && (wanted == TakenBy::Maybe || *how_sure == TakenBy::Always)
        })
        .map(|(_, owner, _)| *owner)
}
