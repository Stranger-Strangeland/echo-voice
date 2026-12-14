// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/hotkeys/parse.rs
//! Parses, checks and formats the global keyboard shortcuts used by Echo Voice.

use crate::hotkeys::chord::{Chord, Side};
use crate::hotkeys::taken::{system_owner, TakenBy};
use crate::types::settings::{HotkeyProblem, Hotkeys};

/// 2026-12-14 (maintainer): a modifier may name its side, "LeftControl" or "RightShift". A plain
/// "Control" means either side. Only a modifier-only shortcut keeps its sides: the system's shortcut registration
/// cannot tell the two keys apart, so a shortcut with a key is stored and registered with no side.
struct ParsedShortcut {
    control: Option<Side>,
    alt: Option<Side>,
    shift: Option<Side>,
    super_key: Option<Side>,
    key: String,
}

fn set_modifier(present: &mut Option<Side>, side: Side) -> Result<(), String> {
    if present.is_some() {
        return Err("Use each modifier only once.".to_string());
    }
    *present = Some(side);
    Ok(())
}

/// Splits "leftcontrol" into the side and the modifier word that follows, or gives Either and the whole word.
fn split_side(word: &str) -> (Side, &str) {
    if let Some(rest) = word.strip_prefix("left") {
        if is_modifier_word(rest) {
            return (Side::Left, rest);
        }
    }
    if let Some(rest) = word.strip_prefix("right") {
        if is_modifier_word(rest) {
            return (Side::Right, rest);
        }
    }
    (Side::Either, word)
}

fn is_modifier_word(word: &str) -> bool {
    matches!(
        word,
        "ctrl" | "control" | "alt" | "option" | "opt" | "shift" | "super" | "cmd" | "command" | "meta" | "win"
    )
}

fn canonical_key(token: &str) -> Option<String> {
    let lower = token.to_ascii_lowercase();
    let named = match lower.as_str() {
        "space" => Some("Space"),
        "enter" => Some("Enter"),
        "tab" => Some("Tab"),
        "backspace" => Some("Backspace"),
        "escape" | "esc" => Some("Escape"),
        "up" => Some("Up"),
        "down" => Some("Down"),
        "left" => Some("Left"),
        "right" => Some("Right"),
        _ => None,
    };
    if let Some(name) = named {
        return Some(name.to_string());
    }
    if token.chars().count() == 1 {
        let character = token.chars().next()?;
        if character.is_ascii_alphanumeric() {
            return Some(character.to_ascii_uppercase().to_string());
        }
    }
    let number = lower.strip_prefix('f')?.parse::<u32>().ok()?;
    if (1..=24).contains(&number) {
        Some(format!("F{number}"))
    } else {
        None
    }
}

fn function_number(key: &str) -> Option<u32> {
    key.strip_prefix('F')?.parse::<u32>().ok()
}

fn parse_shortcut(text: &str) -> Result<ParsedShortcut, String> {
    parse_shortcut_for(text, this_system())
}

/// Reads a shortcut and checks it for one system ("macos", "windows" or "linux"). `parse_shortcut` asks for the
/// system the app was built for; the tests ask for each.
fn parse_shortcut_for(text: &str, system: &str) -> Result<ParsedShortcut, String> {
    let mut parsed = ParsedShortcut {
        control: None,
        alt: None,
        shift: None,
        super_key: None,
        key: String::new(),
    };
    let mut saw_part = false;
    for raw_part in text.split('+') {
        let part = raw_part.trim();
        if part.is_empty() {
            return Err("Use '+' only between the parts of a shortcut.".to_string());
        }
        saw_part = true;
        let lower = part.to_ascii_lowercase();
        let (side, word) = split_side(&lower);
        match word {
            "ctrl" | "control" => set_modifier(&mut parsed.control, side)?,
            "alt" | "option" | "opt" => set_modifier(&mut parsed.alt, side)?,
            "shift" => set_modifier(&mut parsed.shift, side)?,
            "super" | "cmd" | "command" | "meta" | "win" => {
                set_modifier(&mut parsed.super_key, side)?
            }
            _ => {
                match canonical_key(part) {
                    Some(key) if parsed.key.is_empty() => parsed.key = key,
                    Some(key) => {
                        // 2026-12-13 (maintainer): Tab+E was refused with no reason. Say what a shortcut is.
                        return Err(format!(
                            "{first} and {key} are both keys. A shortcut is modifiers (Control, Alt, Shift, the system key) plus one key, and {first} is not a modifier.",
                            first = parsed.key
                        ));
                    }
                    None => {
                        return Err(format!(
                            "Unknown key '{part}'. Use A to Z, 0 to 9, F1 to F24, Space, Enter, Tab, Backspace, Escape or an arrow key."
                        ));
                    }
                }
            }
        }
    }
    if !saw_part {
        return Err("Add one key after the modifiers.".to_string());
    }
    let modifier_count = [parsed.control, parsed.alt, parsed.shift, parsed.super_key]
        .iter()
        .filter(|held| held.is_some())
        .count();
    if parsed.key.is_empty() {
        // 2026-12-13 (maintainer): two or more modifiers alone are a shortcut too (a chord).
        return if modifier_count >= 2 {
            Ok(parsed)
        } else {
            Err("One modifier on its own cannot be a shortcut. Hold two or more modifiers together, or add a key.".to_string())
        };
    }
    let stands_alone = matches!(function_number(&parsed.key), Some(13..=24));
    if modifier_count == 0 && !stands_alone {
        return Err(format!(
            "{} is not a modifier. A shortcut is modifiers (Control, Alt, Shift, the system key) plus one key, or two or more modifiers alone.",
            parsed.key
        ));
    }
    // 2026-12-14 (maintainer, testing Shift+E): Shift alone with a letter or number is ordinary typing.
    if modifier_count == 1 && parsed.shift.is_some() && is_typing_key(&parsed.key) {
        return Err(shift_typing_reason(&parsed.key, system));
    }
    // 2026-12-14 (maintainer): on a Mac, Option with a letter or a number types a special character
    // (Option+E gives an acute accent, Option+2 gives a trade mark sign), the same trap as Shift. Option with
    // Shift is the same. Option with Control or Command types nothing, so it stays allowed, and so do function
    // keys, Space and the arrows. Punctuation keys are not in the shortcut form at all (canonical_key).
    if system == "macos"
        && parsed.alt.is_some()
        && parsed.control.is_none()
        && parsed.super_key.is_none()
        && is_typing_key(&parsed.key)
    {
        return Err(OPTION_TYPING_REASON.to_string());
    }
    Ok(parsed)
}

/// Why Option with a letter, number or punctuation key (and no Control or Command) cannot be a shortcut on a
/// Mac. The window words it the same way (OPTION_TYPING_REASON in key-text.ts).
pub const OPTION_TYPING_REASON: &str = "On a Mac, Option with a letter, number or punctuation key types a special character (\u{2325}E gives \u{B4}). Add Control or Command.";

/// True for a letter or a number, the keys that Shift turns into a capital or a symbol.
fn is_typing_key(key: &str) -> bool {
    key.chars().count() == 1 && key.chars().all(|c| c.is_ascii_alphanumeric())
}

/// The modifier names the way each system words them, for sentences.
fn modifier_words(system: &str) -> &'static str {
    match system {
        "macos" => "Control, Option or Command",
        "windows" => "Ctrl, Alt or Win",
        _ => "Ctrl, Alt or Super",
    }
}

/// Why Shift with only a letter or a number cannot be a shortcut. The window words it the same way (key-text.ts).
pub fn shift_typing_reason(key: &str, system: &str) -> String {
    let (what, makes) = if key.chars().all(|c| c.is_ascii_digit()) {
        ("a number", "a symbol")
    } else {
        ("a letter", "a capital")
    };
    format!(
        "Shift with {what} is ordinary typing (it makes {makes}), so it cannot be a shortcut. Add {} as well, or choose another key.",
        modifier_words(system)
    )
}

/// The modifier's name in the canonical spelling, with its side only when asked (modifier-only shortcuts).
fn named(name: &str, side: Side, with_sides: bool) -> String {
    match (side, with_sides) {
        (Side::Left, true) => format!("Left{name}"),
        (Side::Right, true) => format!("Right{name}"),
        _ => name.to_string(),
    }
}

fn canonical_form(parsed: &ParsedShortcut) -> String {
    // A shortcut with a key keeps no sides: the system cannot tell them apart.
    let with_sides = parsed.key.is_empty();
    let mut parts = Vec::new();
    if let Some(side) = parsed.control {
        parts.push(named("Control", side, with_sides));
    }
    if let Some(side) = parsed.alt {
        parts.push(named("Alt", side, with_sides));
    }
    if let Some(side) = parsed.shift {
        parts.push(named("Shift", side, with_sides));
    }
    if let Some(side) = parsed.super_key {
        parts.push(named("Super", side, with_sides));
    }
    let mut result = parts.join("+");
    if !result.is_empty() && !parsed.key.is_empty() {
        result.push('+');
    }
    result.push_str(&parsed.key);
    result
}

/// Returns a shortcut in canonical Control, Alt, Shift, Super order, or explains why it is invalid.
/// A modifier-only shortcut keeps the sides it names ("LeftControl+LeftShift"); one with a key drops them.
pub fn normalise_shortcut(text: &str) -> Result<String, String> {
    parse_shortcut(text).map(|parsed| canonical_form(&parsed))
}

/// The same as `normalise_shortcut`, checked as one system would ("macos", "windows" or "linux"). Only macOS
/// refuses Option with a letter or a number.
pub fn normalise_shortcut_for(text: &str, system: &str) -> Result<String, String> {
    parse_shortcut_for(text, system).map(|parsed| canonical_form(&parsed))
}

fn parse_field(problems: &mut Vec<HotkeyProblem>, field: &str, text: &str) -> Option<String> {
    match normalise_shortcut(text) {
        Ok(shortcut) => {
            if is_chord(&shortcut) && !chords_supported() {
                problems.push(HotkeyProblem {
                    field: field.to_string(),
                    message: CHORDS_MAC_ONLY.to_string(),
                });
                None
            } else if let Some(owner) = system_owner(&shortcut, this_system(), TakenBy::Always) {
                problems.push(HotkeyProblem {
                    field: field.to_string(),
                    message: taken_message(&shortcut, owner),
                });
                None
            } else if shortcut.ends_with("Escape") {
                problems.push(HotkeyProblem {
                    field: field.to_string(),
                    message: "Esc is kept for cancelling a recording.".to_string(),
                });
                None
            } else {
                Some(shortcut)
            }
        }
        Err(message) => {
            // A plain Escape fails the modifier rule first; the Escape message says more.
            let key = text.rsplit('+').next().unwrap_or("").trim().to_lowercase();
            let message = if key == "escape" || key == "esc" {
                "Esc is kept for cancelling a recording.".to_string()
            } else {
                message
            };
            problems.push(HotkeyProblem { field: field.to_string(), message });
            None
        }
    }
}

fn clash(problems: &mut Vec<HotkeyProblem>, field: &str, used_for: &str) {
    problems.push(HotkeyProblem {
        field: field.to_string(),
        message: format!("This key is already used for {used_for}."),
    });
}

/// The system the app was built for, as `display_shortcut` names it.
pub fn this_system() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    }
}

/// Modifier-only shortcuts are watched with a macOS event monitor; no other system has one built in yet.
pub fn chords_supported() -> bool {
    cfg!(target_os = "macos")
}

/// The refusal for a modifier-only shortcut on a system that cannot watch for one.
pub const CHORDS_MAC_ONLY: &str = "Modifier-only shortcuts work on macOS only for now.";

/// True when the (valid, canonical) shortcut is modifiers alone, such as "Control+Shift".
pub fn is_chord(shortcut: &str) -> bool {
    matches!(parse_shortcut(shortcut), Ok(parsed) if parsed.key.is_empty())
}

/// The modifiers of a modifier-only shortcut, as (control, alt, shift, super), each with the side it asks for
/// (None when it is not part of the shortcut). None for any other shortcut.
pub fn chord_modifiers(shortcut: &str) -> Option<(Option<Side>, Option<Side>, Option<Side>, Option<Side>)> {
    let parsed = parse_shortcut(shortcut).ok()?;
    if parsed.key.is_empty() {
        Some((parsed.control, parsed.alt, parsed.shift, parsed.super_key))
    } else {
        None
    }
}

/// The sentence for a shortcut the system already uses, naming the owner when it is a known one.
pub fn taken_message(shortcut: &str, owner: &str) -> String {
    let shown = display_shortcut(shortcut, this_system());
    let system = match this_system() {
        "macos" => "macOS",
        "windows" => "Windows",
        _ => "The desktop",
    };
    format!("{system} already uses {shown} to {owner}. Choose another shortcut.")
}

/// The sentence for a registration that failed: the system or another app already holds the shortcut.
pub fn registration_failed_message(shortcut: &str) -> String {
    match system_owner(shortcut, this_system(), TakenBy::Maybe) {
        Some(owner) => taken_message(shortcut, owner),
        None => {
            let shown = display_shortcut(shortcut, this_system());
            let system = match this_system() {
                "macos" => "macOS",
                "windows" => "Windows",
                _ => "The desktop",
            };
            format!("{system} or another app already uses {shown}. Choose another shortcut.")
        }
    }
}

/// The four shortcut fields in the order they are checked, with what each is used for.
fn fields(hotkeys: &Hotkeys) -> [(&'static str, &'static str, Option<&str>); 4] {
    [
        ("toggle", "start and stop", Some(hotkeys.toggle.as_str())),
        ("stop", "stop", hotkeys.stop.as_deref()),
        ("pasteLast", "paste last", Some(hotkeys.paste_last.as_str())),
        ("typeOut", "type it out", Some(hotkeys.type_out.as_str())),
    ]
}

/// True when one press of keys could be both shortcuts. Two shortcuts with a key overlap when they are the same.
/// Two modifier-only shortcuts overlap when they use the same modifiers and no modifier is left on one and
/// right on the other: "Control+Shift" overlaps "LeftControl+LeftShift" and "RightControl+RightShift", but those two
/// do not overlap each other. A modifier-only shortcut never overlaps one with a key.
pub fn shortcuts_overlap(a: &str, b: &str) -> bool {
    match (Chord::from_shortcut(a), Chord::from_shortcut(b)) {
        (Some(x), Some(y)) => x.overlaps(&y),
        (None, None) => a == b,
        _ => false,
    }
}

/// Lists invalid, reserved and clashing hotkeys under their window field names.
pub fn hotkey_problems(hotkeys: &Hotkeys) -> Vec<HotkeyProblem> {
    let mut problems = Vec::new();
    let mut seen: Vec<(&str, &str, String)> = Vec::new();
    for (field, used_for, text) in fields(hotkeys) {
        let Some(text) = text else { continue };
        let Some(shortcut) = parse_field(&mut problems, field, text) else { continue };
        // One problem for each field: the first earlier field that holds the same shortcut.
        if let Some((_, earlier_use, _)) = seen.iter().find(|(_, _, held)| shortcuts_overlap(held, &shortcut)) {
            clash(&mut problems, field, earlier_use);
        }
        seen.push((field, used_for, shortcut));
    }
    problems
}

/// The words for a side on a system with no symbols.
fn side_word(side: Side) -> &'static str {
    match side {
        Side::Left => "Left ",
        Side::Right => "Right ",
        Side::Either => "",
    }
}

/// Formats a valid shortcut with the modifier names or symbols used by one operating system.
///
/// 2026-12-14 (maintainer): a modifier with a side is shown with it. On macOS each is "Left ⌃" or
/// "Right ⇧", written apart ("Left ⌃ Left ⇧"); a plain modifier is its symbol alone ("⌃⇧" when none names a side).
/// Elsewhere it is "Left Ctrl+Left Shift". A shortcut with a key shows no sides: it takes either key.
pub fn display_shortcut(shortcut: &str, system: &str) -> String {
    let Ok(parsed) = parse_shortcut(shortcut) else {
        // CHOICE: An invalid stored value is shown trimmed so the person can still identify it.
        return shortcut.trim().to_string();
    };
    let with_sides = parsed.key.is_empty();
    // Each modifier held, with the side it names and its label on this system.
    let held: Vec<(Side, &str)> = [
        (parsed.control, "\u{2303}", "Ctrl", "Ctrl"),
        (parsed.alt, "\u{2325}", "Alt", "Alt"),
        (parsed.shift, "\u{21E7}", "Shift", "Shift"),
        (parsed.super_key, "\u{2318}", "Win", "Super"),
    ]
    .into_iter()
    .filter_map(|(side, mac, windows, linux)| {
        let name = match system {
            "macos" => mac,
            "windows" => windows,
            // CHOICE: Systems other than macOS and Windows use the Linux labels.
            _ => linux,
        };
        side.map(|side| (if with_sides { side } else { Side::Either }, name))
    })
    .collect();
    if system == "macos" {
        let any_side = held.iter().any(|(side, _)| *side != Side::Either);
        let modifiers = if any_side {
            held.iter()
                .map(|(side, name)| format!("{}{name}", side_word(*side)))
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            held.iter().map(|(_, name)| *name).collect::<String>()
        };
        if parsed.key.is_empty() {
            modifiers
        } else if modifiers.is_empty() {
            parsed.key
        } else {
            format!("{modifiers} {}", parsed.key)
        }
    } else {
        let mut parts: Vec<String> =
            held.iter().map(|(side, name)| format!("{}{name}", side_word(*side))).collect();
        if !parsed.key.is_empty() {
            parts.push(parsed.key);
        }
        parts.join("+")
    }
}

/// Converts a valid shortcut to the accelerator spelling accepted by Tauri's global-shortcut plugin.
pub fn tauri_accelerator(shortcut: &str) -> String {
    let Ok(parsed) = parse_shortcut(shortcut) else {
        // CHOICE: Registration reports invalid values separately, so preserve an invalid value here.
        return shortcut.trim().to_string();
    };
    // Checked against global-hotkey's parser: it accepts ARROWUP/UP etc. (case-insensitive), plus Space, Enter, Tab, Backspace, Escape/Esc, A or KeyA, 0 or Digit0, F1 to F24.
    let key = match parsed.key.as_str() {
        "Up" => "ArrowUp",
        "Down" => "ArrowDown",
        "Left" => "ArrowLeft",
        "Right" => "ArrowRight",
        other => other,
    };
    let mut accelerated = ParsedShortcut { key: key.to_string(), ..parsed };
    canonical_form(&mut accelerated)
}
