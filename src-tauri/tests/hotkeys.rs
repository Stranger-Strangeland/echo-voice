// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/hotkeys.rs
// Tests the hotkey shortcut parser and the tap and hold press tracker of Echo Voice.

use echo_voice_lib::hotkeys::chord::{
    held_from_flags, raw, Chord, ChordOutput, ChordTracker, Held, Side, Sides, SETTLE_MS,
};
use echo_voice_lib::hotkeys::parse::{
    chords_supported, display_shortcut, hotkey_problems, is_chord, normalise_shortcut,
    normalise_shortcut_for, registration_failed_message, shortcuts_overlap, CHORDS_MAC_ONLY, OPTION_TYPING_REASON,
};
use echo_voice_lib::hotkeys::taken::{system_owner, TakenBy};
use echo_voice_lib::hotkeys::press::{PressAction, PressTracker};
use echo_voice_lib::types::settings::Hotkeys;

// Case 1: modifiers are put in the order Control, Alt, Shift, Super, with the key last.
#[test]
fn normalise_shortcut_orders_modifiers_and_names_super() {
    assert_eq!(
        normalise_shortcut("alt+ctrl+space").unwrap(),
        "Control+Alt+Space"
    );
    // "cmd" is read as Super, so it is written last, after Shift.
    assert_eq!(normalise_shortcut("cmd+shift+d").unwrap(), "Shift+Super+D");
}

// Case 2: F13 to F24 may stand alone; any other key needs a modifier.
#[test]
fn normalise_shortcut_allows_f13_alone_and_refuses_bare_keys() {
    assert_eq!(normalise_shortcut("F13").unwrap(), "F13");
    // 2026-12-13 (maintainer): a refusal says why.
    let bare_d = normalise_shortcut("D").unwrap_err();
    assert!(bare_d.starts_with("D is not a modifier."), "{bare_d}");
    let bare_f1 = normalise_shortcut("F1").unwrap_err();
    assert!(bare_f1.starts_with("F1 is not a modifier."), "{bare_f1}");
}

// Case 3: the toggle and paste-last keys must differ; the problem sits on the later field.
#[test]
fn hotkey_problems_names_a_reused_key_on_paste_last() {
    let mut hotkeys = Hotkeys::default();
    hotkeys.paste_last = hotkeys.toggle.clone();
    let problems = hotkey_problems(&hotkeys);
    let on_paste_last: Vec<&echo_voice_lib::types::settings::HotkeyProblem> = problems
        .iter()
        .filter(|p| p.field == "pasteLast")
        .collect();
    assert_eq!(on_paste_last.len(), 1, "one problem on pasteLast");
    assert!(
        on_paste_last[0].message.contains("start and stop"),
        "message names start and stop: {}",
        on_paste_last[0].message
    );
}

// Case 4: Escape is kept for cancelling, with or without a modifier.
#[test]
fn hotkey_problems_keeps_escape_for_cancelling() {
    let mut plain = Hotkeys::default();
    plain.stop = Some("Escape".to_string());
    let problems = hotkey_problems(&plain);
    assert!(
        problems
            .iter()
            .any(|p| p.message.contains("Esc is kept for cancelling")),
        "a plain Escape is refused"
    );

    let mut with_modifier = Hotkeys::default();
    with_modifier.stop = Some("Control+Escape".to_string());
    let problems = hotkey_problems(&with_modifier);
    assert!(
        problems
            .iter()
            .any(|p| p.message.contains("Esc is kept for cancelling")),
        "Escape with a modifier is refused too"
    );
}

// How a shortcut is shown on each system.
#[test]
fn display_shortcut_shows_keys_per_system() {
    // CHOICE: the exact symbols: macOS writes the modifiers together then the key.
    assert_eq!(display_shortcut("Control+Alt+Space", "macos"), "\u{2303}\u{2325} Space");
    assert_eq!(display_shortcut("Control+Alt+Space", "windows"), "Ctrl+Alt+Space");
}

// Case 6: a tap starts and stops; a short tap does not stop on release.
#[test]
fn press_tracker_tap_starts_and_a_later_press_stops() {
    let mut tracker = PressTracker::new();
    assert_eq!(tracker.on_press(0, false, false), PressAction::Start);
    assert_eq!(tracker.on_release(150, 400, false), PressAction::Nothing);
    assert_eq!(tracker.on_press(2_000, true, false), PressAction::Stop);
}

// Case 7: holding for the hold time or longer stops on release (push to talk).
#[test]
fn press_tracker_hold_at_400_ms_stops_on_release() {
    let mut tracker = PressTracker::new();
    assert_eq!(tracker.on_press(0, false, false), PressAction::Start);
    assert_eq!(tracker.on_release(450, 400, false), PressAction::Stop);
}

// Case 8: a release just under the hold time does nothing.
#[test]
fn press_tracker_hold_at_200_ms_released_early_does_nothing() {
    let mut tracker = PressTracker::new();
    assert_eq!(tracker.on_press(0, false, false), PressAction::Start);
    assert_eq!(tracker.on_release(199, 200, false), PressAction::Nothing);
}

// Case 9: the hold time is the boundary; one millisecond either side differs.
#[test]
fn press_tracker_hold_at_1000_ms_boundary() {
    let mut early = PressTracker::new();
    assert_eq!(early.on_press(0, false, false), PressAction::Start);
    assert_eq!(early.on_release(999, 1_000, false), PressAction::Nothing);

    let mut exact = PressTracker::new();
    assert_eq!(exact.on_press(0, false, false), PressAction::Start);
    assert_eq!(exact.on_release(1_000, 1_000, false), PressAction::Stop);
}

// Case 10: a key repeat while the key is down does nothing.
#[test]
fn press_tracker_ignores_a_repeat_press_while_down() {
    let mut tracker = PressTracker::new();
    assert_eq!(tracker.on_press(0, false, false), PressAction::Start);
    // CHOICE: the repeat arrives 30 ms later, still with the key held down.
    assert_eq!(tracker.on_press(30, false, false), PressAction::Nothing);
}

// Case 11: with a separate stop key, the toggle key only starts.
#[test]
fn press_tracker_with_separate_stop_toggle_only_starts() {
    let mut tracker = PressTracker::new();
    assert_eq!(tracker.on_press(0, false, true), PressAction::Start);
    // Whatever the hold time, the release does nothing when a stop key is set.
    assert_eq!(tracker.on_release(150, 400, true), PressAction::Nothing);
    assert_eq!(tracker.on_release(5_000, 400, true), PressAction::Nothing);
}

// ---- 2026-12-13 (maintainer's test at the keyboard): refusals, chords, the Type it out key. ----

fn problem_on<'a>(
    problems: &'a [echo_voice_lib::types::settings::HotkeyProblem],
    field: &str,
) -> Option<&'a str> {
    problems.iter().find(|p| p.field == field).map(|p| p.message.as_str())
}

#[test]
fn two_keys_such_as_tab_and_e_are_refused_with_the_reason() {
    let message = normalise_shortcut("Tab+E").unwrap_err();
    assert!(message.contains("Tab and E are both keys"), "{message}");
    assert!(message.contains("Tab is not a modifier"), "{message}");
}

#[test]
fn a_bare_tab_says_tab_is_not_a_modifier() {
    let message = normalise_shortcut("Tab").unwrap_err();
    assert!(message.starts_with("Tab is not a modifier."), "{message}");
}

#[test]
fn two_modifiers_alone_are_a_shortcut_and_one_is_not() {
    assert_eq!(normalise_shortcut("shift+ctrl").unwrap(), "Control+Shift");
    assert_eq!(normalise_shortcut("cmd+option").unwrap(), "Alt+Super");
    assert!(is_chord("Control+Shift"));
    assert!(!is_chord("Control+Shift+T"));
    let one = normalise_shortcut("Control").unwrap_err();
    assert!(one.contains("One modifier on its own"), "{one}");
}

#[test]
fn a_chord_is_shown_without_a_key() {
    assert_eq!(display_shortcut("Control+Shift", "macos"), "\u{2303}\u{21E7}");
    assert_eq!(display_shortcut("Control+Shift", "windows"), "Ctrl+Shift");
    assert_eq!(display_shortcut("Alt+Super", "macos"), "\u{2325}\u{2318}");
}

#[test]
fn a_chord_is_allowed_on_macos_only() {
    let mut hotkeys = Hotkeys::default();
    hotkeys.stop = Some("Control+Shift".to_string());
    let problems = hotkey_problems(&hotkeys);
    if chords_supported() {
        assert!(problem_on(&problems, "stop").is_none(), "{problems:?}");
    } else {
        assert_eq!(problem_on(&problems, "stop"), Some(CHORDS_MAC_ONLY));
    }
}

#[test]
fn the_type_out_key_has_a_default_and_clashes_with_the_others() {
    let hotkeys = Hotkeys::default();
    assert_eq!(hotkeys.type_out, "Control+Alt+T");
    assert!(hotkey_problems(&hotkeys).is_empty());

    let mut same_as_toggle = Hotkeys::default();
    same_as_toggle.type_out = same_as_toggle.toggle.clone();
    let problems = hotkey_problems(&same_as_toggle);
    assert!(problem_on(&problems, "typeOut").unwrap().contains("start and stop"));

    let mut same_as_paste = Hotkeys::default();
    same_as_paste.type_out = "alt+ctrl+v".to_string();
    let problems = hotkey_problems(&same_as_paste);
    assert!(problem_on(&problems, "typeOut").unwrap().contains("paste last"));

    let mut same_as_stop = Hotkeys::default();
    same_as_stop.stop = Some("Control+Alt+T".to_string());
    let problems = hotkey_problems(&same_as_stop);
    assert!(problem_on(&problems, "typeOut").unwrap().contains("stop"));
}

#[test]
fn a_settings_file_without_the_type_out_key_loads_the_default() {
    let hotkeys: Hotkeys = serde_json::from_str(r#"{"toggle":"Control+Shift+D","holdMs":500}"#).unwrap();
    assert_eq!(hotkeys.type_out, "Control+Alt+T");
    assert_eq!(hotkeys.toggle, "Control+Shift+D");
    let written = serde_json::to_string(&hotkeys).unwrap();
    assert!(written.contains("\"typeOut\":\"Control+Alt+T\""), "{written}");
}

#[test]
fn well_known_system_shortcuts_are_named() {
    assert_eq!(system_owner("Alt+Super+Space", "macos", TakenBy::Always), Some("open a Finder search window"));
    assert_eq!(system_owner("Super+Space", "macos", TakenBy::Always), Some("open Spotlight search"));
    // Control+Alt+Space is Echo Voice's own default, so it is named only after a failed registration.
    assert_eq!(system_owner("Control+Alt+Space", "macos", TakenBy::Always), None);
    assert!(system_owner("Control+Alt+Space", "macos", TakenBy::Maybe).unwrap().contains("input source"));
    assert_eq!(system_owner("Control+Alt+V", "macos", TakenBy::Maybe), None);
}

#[cfg(target_os = "macos")]
#[test]
fn option_command_space_is_refused_with_its_owner() {
    let mut hotkeys = Hotkeys::default();
    hotkeys.paste_last = "Alt+Super+Space".to_string();
    let problems = hotkey_problems(&hotkeys);
    let message = problem_on(&problems, "pasteLast").unwrap();
    assert!(message.contains("macOS already uses"), "{message}");
    assert!(message.contains("Finder search window"), "{message}");
    // The default toggle is never refused up front.
    assert!(problem_on(&problems, "toggle").is_none());
}

#[test]
fn a_failed_registration_says_the_system_or_another_app_has_it() {
    let message = registration_failed_message("Control+Alt+F7");
    assert!(message.contains("already uses"), "{message}");
    assert!(message.contains("another app"), "{message}");
    let named = registration_failed_message("Control+Alt+Space");
    if cfg!(target_os = "macos") {
        assert!(named.contains("input source"), "{named}");
    }
}

// ---- The chord tracker ----

// Held keys, written by side.
const LEFT: Sides = Sides { left: true, right: false };
const NO: Sides = Sides { left: false, right: false };

const fn held(control: Sides, alt: Sides, shift: Sides, command: Sides) -> Held {
    Held { control, alt, shift, command }
}

const CONTROL_SHIFT: Held = held(LEFT, NO, LEFT, NO);
const CONTROL: Held = held(LEFT, NO, NO, NO);
const SHIFT: Held = held(NO, NO, LEFT, NO);
const NONE: Held = held(NO, NO, NO, NO);
const CONTROL_SHIFT_COMMAND: Held = held(LEFT, NO, LEFT, LEFT);

/// The chord Control+Shift, either side.
fn either_pair() -> Chord {
    Chord { control: Some(Side::Either), shift: Some(Side::Either), ..Chord::default() }
}

fn tracker() -> ChordTracker<&'static str> {
    let mut tracker = ChordTracker::new();
    tracker.set_chords(vec![(either_pair(), "toggle")]);
    tracker
}

#[test]
fn a_chord_presses_after_it_settles_and_releases_when_one_modifier_lifts() {
    let mut t = tracker();
    assert!(t.on_flags(0, CONTROL).is_empty());
    assert!(t.on_flags(30, CONTROL_SHIFT).is_empty());
    assert_eq!(t.next_deadline(), Some(30 + SETTLE_MS));
    assert!(t.tick(100).is_empty(), "too early");
    assert_eq!(t.tick(30 + SETTLE_MS), vec![ChordOutput::Press("toggle")]);
    assert_eq!(t.next_deadline(), None);
    assert_eq!(t.on_flags(900, SHIFT), vec![ChordOutput::Release("toggle")]);
    assert!(t.on_flags(910, NONE).is_empty());
}

#[test]
fn a_key_pressed_before_the_chord_settles_stops_it_firing() {
    let mut t = tracker();
    t.on_flags(0, CONTROL);
    t.on_flags(10, CONTROL_SHIFT);
    assert!(t.on_key().is_empty(), "nothing was pressed yet to cancel");
    assert!(t.tick(1_000).is_empty(), "Control+Shift+T never counts as the chord");
    // The block lasts until every modifier is let go.
    t.on_flags(1_100, CONTROL);
    t.on_flags(1_150, CONTROL_SHIFT);
    assert!(t.tick(2_000).is_empty());
    t.on_flags(2_100, NONE);
    t.on_flags(3_000, CONTROL);
    t.on_flags(3_010, CONTROL_SHIFT);
    assert_eq!(t.tick(3_010 + SETTLE_MS), vec![ChordOutput::Press("toggle")]);
}

#[test]
fn a_key_pressed_while_the_chord_is_down_cancels_it() {
    let mut t = tracker();
    t.on_flags(0, CONTROL_SHIFT);
    assert_eq!(t.tick(SETTLE_MS), vec![ChordOutput::Press("toggle")]);
    assert_eq!(t.on_key(), vec![ChordOutput::Cancel("toggle")]);
    // Lifting afterwards says nothing more.
    assert!(t.on_flags(500, CONTROL).is_empty());
}

#[test]
fn an_extra_modifier_releases_the_chord_and_is_not_the_chord() {
    let mut t = tracker();
    t.on_flags(0, CONTROL_SHIFT);
    t.tick(SETTLE_MS);
    assert_eq!(t.on_flags(400, CONTROL_SHIFT_COMMAND), vec![ChordOutput::Release("toggle")]);
    assert!(t.tick(5_000).is_empty());
}

#[test]
fn a_single_modifier_or_the_wrong_pair_never_fires() {
    let mut t = tracker();
    t.on_flags(0, CONTROL);
    assert!(t.tick(1_000).is_empty());
    t.on_flags(1_100, SHIFT);
    assert!(t.tick(2_000).is_empty());
}

#[test]
fn two_chords_are_told_apart_and_replacing_them_releases_a_held_one() {
    let mut t: ChordTracker<&'static str> = ChordTracker::new();
    let with_command = Chord { command: Some(Side::Either), ..either_pair() };
    t.set_chords(vec![(either_pair(), "toggle"), (with_command, "typeout")]);
    t.on_flags(0, CONTROL_SHIFT);
    // A third modifier arrives before the settle time: the first chord is dropped, the second waits.
    t.on_flags(50, CONTROL_SHIFT_COMMAND);
    assert!(t.tick(SETTLE_MS).is_empty(), "the second chord settles later");
    assert_eq!(t.tick(50 + SETTLE_MS), vec![ChordOutput::Press("typeout")]);
    assert_eq!(t.set_chords(vec![]), vec![ChordOutput::Release("typeout")]);
}

// ---- Left and right (2026-12-14, maintainer) ----

#[test]
fn sides_are_kept_for_a_chord_and_dropped_for_a_shortcut_with_a_key() {
    assert_eq!(normalise_shortcut("leftctrl+leftshift").unwrap(), "LeftControl+LeftShift");
    assert_eq!(normalise_shortcut("LeftShift+RightControl").unwrap(), "RightControl+LeftShift");
    assert_eq!(normalise_shortcut("RightOption+LeftCommand").unwrap(), "RightAlt+LeftSuper");
    // Old strings are still valid, with no side: either hand.
    assert_eq!(normalise_shortcut("Control+Shift").unwrap(), "Control+Shift");
    assert_eq!(normalise_shortcut("Control+Alt+Space").unwrap(), "Control+Alt+Space");
    // A shortcut with a key cannot tell the sides apart, so they are dropped.
    assert_eq!(normalise_shortcut("LeftControl+LeftAlt+Space").unwrap(), "Control+Alt+Space");
    // The arrow keys are still keys, not sides.
    assert_eq!(normalise_shortcut("Control+Left").unwrap(), "Control+Left");
    assert_eq!(normalise_shortcut("Alt+Right").unwrap(), "Alt+Right");
    assert!(is_chord("LeftControl+LeftShift"));
    assert!(!is_chord("LeftControl+Space"));
}

#[test]
fn both_hands_of_one_modifier_are_one_modifier_used_twice() {
    let message = normalise_shortcut("LeftControl+RightControl").unwrap_err();
    assert!(message.contains("only once"), "{message}");
    let one = normalise_shortcut("LeftShift").unwrap_err();
    assert!(one.contains("One modifier on its own"), "{one}");
}

#[test]
fn sided_chords_show_their_sides() {
    assert_eq!(
        display_shortcut("LeftControl+LeftShift", "macos"),
        "Left \u{2303} Left \u{21E7}"
    );
    assert_eq!(display_shortcut("RightAlt+LeftSuper", "macos"), "Right \u{2325} Left \u{2318}");
    // One side named and one not: the plain one is its symbol alone.
    assert_eq!(display_shortcut("LeftControl+Shift", "macos"), "Left \u{2303} \u{21E7}");
    assert_eq!(display_shortcut("LeftControl+LeftShift", "windows"), "Left Ctrl+Left Shift");
    assert_eq!(display_shortcut("RightControl+RightSuper", "linux"), "Right Ctrl+Right Super");
    assert_eq!(display_shortcut("RightControl+RightSuper", "windows"), "Right Ctrl+Right Win");
    // An old string still shows as before.
    assert_eq!(display_shortcut("Control+Shift", "macos"), "\u{2303}\u{21E7}");
    // A key shortcut never shows a side.
    assert_eq!(display_shortcut("LeftControl+Space", "macos"), "\u{2303} Space");
}

fn chord(text: &str) -> Chord {
    Chord::from_shortcut(text).unwrap()
}

/// Control, Alt, Shift and Command, each as a pair of (left, right) key states.
fn keys(control: (bool, bool), alt: (bool, bool), shift: (bool, bool), command: (bool, bool)) -> Held {
    let sides = |(left, right): (bool, bool)| Sides { left, right };
    Held { control: sides(control), alt: sides(alt), shift: sides(shift), command: sides(command) }
}

const UP: (bool, bool) = (false, false);
const L: (bool, bool) = (true, false);
const R: (bool, bool) = (false, true);
const LR: (bool, bool) = (true, true);

#[test]
fn a_sided_chord_fires_only_when_exactly_those_keys_are_held() {
    let left_left = chord("LeftControl+LeftShift");
    assert!(left_left.matches(&keys(L, UP, L, UP)));
    // The right hand's keys are not the left hand's.
    assert!(!left_left.matches(&keys(R, UP, R, UP)));
    assert!(!left_left.matches(&keys(L, UP, R, UP)));
    assert!(!left_left.matches(&keys(R, UP, L, UP)));
    // Both Control keys, or any other modifier, spoils it.
    assert!(!left_left.matches(&keys(LR, UP, L, UP)));
    assert!(!left_left.matches(&keys(L, UP, LR, UP)));
    assert!(!left_left.matches(&keys(L, L, L, UP)));
    assert!(!left_left.matches(&keys(L, UP, L, R)));
    assert!(!left_left.matches(&keys(L, UP, UP, UP)));
    assert!(!left_left.matches(&keys(UP, UP, UP, UP)));
}

#[test]
fn an_unsided_chord_takes_either_hand() {
    let either = chord("Control+Shift");
    for control in [L, R, LR] {
        for shift in [L, R, LR] {
            assert!(either.matches(&keys(control, UP, shift, UP)), "{control:?} {shift:?}");
        }
    }
    assert!(!either.matches(&keys(L, L, L, UP)));
    assert!(!either.matches(&keys(L, UP, UP, UP)));
    let mixed = chord("LeftControl+Shift");
    assert!(mixed.matches(&keys(L, UP, R, UP)));
    assert!(mixed.matches(&keys(L, UP, L, UP)));
    assert!(!mixed.matches(&keys(R, UP, L, UP)));
}

#[test]
fn the_tracker_follows_a_sided_chord_and_ignores_the_other_hand() {
    let mut t: ChordTracker<&'static str> = ChordTracker::new();
    t.set_chords(vec![(chord("LeftControl+LeftShift"), "toggle")]);
    // The right-hand pair never starts anything.
    t.on_flags(0, keys(R, UP, UP, UP));
    t.on_flags(10, keys(R, UP, R, UP));
    assert!(t.tick(10 + SETTLE_MS).is_empty());
    assert_eq!(t.next_deadline(), None);
    t.on_flags(100, NONE);
    // The left-hand pair does.
    t.on_flags(200, keys(L, UP, UP, UP));
    t.on_flags(210, keys(L, UP, L, UP));
    assert_eq!(t.tick(210 + SETTLE_MS), vec![ChordOutput::Press("toggle")]);
    // Adding the right Control spoils it.
    assert_eq!(t.on_flags(900, keys(LR, UP, L, UP)), vec![ChordOutput::Release("toggle")]);
}

#[test]
fn left_and_right_chords_can_live_side_by_side() {
    let mut t: ChordTracker<&'static str> = ChordTracker::new();
    t.set_chords(vec![
        (chord("LeftControl+LeftShift"), "toggle"),
        (chord("RightControl+RightShift"), "typeout"),
    ]);
    t.on_flags(0, keys(R, UP, R, UP));
    assert_eq!(t.tick(SETTLE_MS), vec![ChordOutput::Press("typeout")]);
}

#[test]
fn overlap_treats_an_unsided_chord_as_both_hands() {
    assert!(shortcuts_overlap("Control+Shift", "LeftControl+LeftShift"));
    assert!(shortcuts_overlap("Control+Shift", "RightControl+RightShift"));
    assert!(shortcuts_overlap("LeftControl+Shift", "Control+RightShift"));
    assert!(shortcuts_overlap("Control+Shift", "Control+Shift"));
    assert!(!shortcuts_overlap("LeftControl+LeftShift", "RightControl+RightShift"));
    assert!(!shortcuts_overlap("LeftControl+LeftShift", "LeftControl+RightShift"));
    // Different modifiers are different chords, and a chord is not a shortcut with a key.
    assert!(!shortcuts_overlap("Control+Shift", "Control+Alt"));
    assert!(!shortcuts_overlap("Control+Shift", "Control+Shift+Alt"));
    assert!(!shortcuts_overlap("Control+Shift", "Control+Shift+T"));
    assert!(shortcuts_overlap("Control+Alt+Space", "Control+Alt+Space"));
    assert!(!shortcuts_overlap("Control+Alt+Space", "Control+Alt+V"));
}

#[test]
fn a_clash_check_uses_overlap() {
    let mut hotkeys = Hotkeys::default();
    hotkeys.toggle = "Control+Shift".to_string();
    hotkeys.stop = Some("LeftControl+LeftShift".to_string());
    let problems = hotkey_problems(&hotkeys);
    if chords_supported() {
        assert!(problem_on(&problems, "stop").unwrap().contains("start and stop"), "{problems:?}");
    }

    let mut apart = Hotkeys::default();
    apart.toggle = "LeftControl+LeftShift".to_string();
    apart.stop = Some("RightControl+RightShift".to_string());
    let problems = hotkey_problems(&apart);
    assert!(problem_on(&problems, "stop").is_none(), "{problems:?}");
}

#[test]
fn old_settings_files_still_load_and_work() {
    let camel: Hotkeys = serde_json::from_str(r#"{"toggle":"Control+Shift","pasteLast":"Control+Alt+V"}"#).unwrap();
    assert!(hotkey_problems(&camel).iter().all(|p| p.field != "toggle" || !chords_supported()));
    assert!(chord("Control+Shift").matches(&keys(L, UP, R, UP)));
    let space: Hotkeys = serde_json::from_str(r#"{"toggle":"Control+Alt+Space"}"#).unwrap();
    assert!(hotkey_problems(&space).is_empty());
}

#[test]
fn shift_with_a_letter_or_number_is_refused_as_typing() {
    let message = normalise_shortcut("Shift+E").unwrap_err();
    assert!(message.contains("Shift with a letter is ordinary typing"), "{message}");
    assert!(message.contains("capital"), "{message}");
    assert!(!message.contains("below"), "{message}");
    let digit = normalise_shortcut("shift+7").unwrap_err();
    assert!(digit.contains("Shift with a number is ordinary typing"), "{digit}");
    // With another modifier, or with a key that is not typing, Shift is fine.
    assert_eq!(normalise_shortcut("Shift+Control+E").unwrap(), "Control+Shift+E");
    assert_eq!(normalise_shortcut("Shift+F5").unwrap(), "Shift+F5");
    assert_eq!(normalise_shortcut("Shift+Space").unwrap(), "Shift+Space");
    let mut hotkeys = Hotkeys::default();
    hotkeys.toggle = "Shift+E".to_string();
    let problems = hotkey_problems(&hotkeys);
    assert!(problem_on(&problems, "toggle").unwrap().contains("ordinary typing"));
}

const MAC_REASON: &str = "On a Mac, Option with a letter, number or punctuation key types a special character (\u{2325}E gives \u{B4}). Add Control or Command.";

#[test]
fn on_a_mac_option_with_a_letter_or_number_is_refused_as_typing() {
    assert_eq!(OPTION_TYPING_REASON, MAC_REASON);
    for text in ["Alt+E", "option+e", "Alt+2", "Alt+0", "LeftAlt+Z", "Alt+Shift+E", "Shift+Alt+7"] {
        assert_eq!(normalise_shortcut_for(text, "macos").unwrap_err(), MAC_REASON, "{text}");
    }
}

#[test]
fn on_a_mac_option_with_control_or_command_or_a_non_typing_key_is_still_a_shortcut() {
    for (text, canonical) in [
        ("Control+Alt+T", "Control+Alt+T"),
        ("Alt+Super+V", "Alt+Super+V"),
        ("opt+cmd+v", "Alt+Super+V"),
        ("Control+Alt+Shift+E", "Control+Alt+Shift+E"),
        ("Alt+Shift+Super+4", "Alt+Shift+Super+4"),
        ("Alt+Space", "Alt+Space"),
        ("Alt+F5", "Alt+F5"),
        ("Alt+Up", "Alt+Up"),
        ("Alt+Tab", "Alt+Tab"),
        ("Alt+Enter", "Alt+Enter"),
        ("Alt+Backspace", "Alt+Backspace"),
    ] {
        assert_eq!(normalise_shortcut_for(text, "macos").unwrap(), canonical, "{text}");
    }
    // Modifiers alone are a chord, not typing.
    assert_eq!(normalise_shortcut_for("Alt+Shift", "macos").unwrap(), "Alt+Shift");
    assert_eq!(normalise_shortcut_for("LeftAlt+LeftControl", "macos").unwrap(), "LeftControl+LeftAlt");
}

#[test]
fn windows_and_linux_keep_alt_with_a_letter() {
    for system in ["windows", "linux"] {
        assert_eq!(normalise_shortcut_for("Alt+E", system).unwrap(), "Alt+E");
        assert_eq!(normalise_shortcut_for("Alt+2", system).unwrap(), "Alt+2");
        assert_eq!(normalise_shortcut_for("Alt+Shift+E", system).unwrap(), "Alt+Shift+E");
        // Shift alone is still refused everywhere.
        assert!(normalise_shortcut_for("Shift+E", system).unwrap_err().contains("ordinary typing"));
    }
    // And Shift alone on a Mac still gets its own reason.
    assert!(normalise_shortcut_for("Shift+E", "macos").unwrap_err().contains("Shift with a letter"));
}

#[test]
fn the_default_hotkeys_pass_and_a_saved_option_letter_is_reported_by_the_check() {
    // The defaults are Control+Alt+Space, Control+Alt+V and Control+Alt+T, all allowed.
    assert!(hotkey_problems(&Hotkeys::default()).is_empty());
    let mut hotkeys = Hotkeys::default();
    hotkeys.paste_last = "Alt+E".to_string();
    let problems = hotkey_problems(&hotkeys);
    if cfg!(target_os = "macos") {
        assert_eq!(problem_on(&problems, "pasteLast"), Some(MAC_REASON));
    } else {
        assert!(problem_on(&problems, "pasteLast").is_none());
    }
}

// ---- Reading the raw flags of a modifier event ----

#[test]
fn raw_flags_tell_the_hands_apart() {
    let none = Held::default();
    // Left Control and left Shift: the generic bits plus the left device bits.
    let flags = raw::CONTROL | raw::LEFT_CONTROL | raw::SHIFT | raw::LEFT_SHIFT;
    assert_eq!(held_from_flags(flags, raw::KEY_LEFT_SHIFT, &none), keys(L, UP, L, UP));
    // Right Control and right Shift.
    let flags = raw::CONTROL | raw::RIGHT_CONTROL | raw::SHIFT | raw::RIGHT_SHIFT;
    assert_eq!(held_from_flags(flags, raw::KEY_RIGHT_SHIFT, &none), keys(R, UP, R, UP));
    // Both Control keys, and Option and Command on the right.
    let flags = raw::CONTROL | raw::LEFT_CONTROL | raw::RIGHT_CONTROL | raw::OPTION | raw::RIGHT_OPTION
        | raw::COMMAND | raw::RIGHT_COMMAND;
    assert_eq!(held_from_flags(flags, raw::KEY_RIGHT_CONTROL, &none), keys(LR, R, UP, R));
    // A device bit with no generic flag is stale and is ignored; nothing held reads as empty.
    assert_eq!(held_from_flags(raw::LEFT_SHIFT, raw::KEY_LEFT_SHIFT, &none), Held::default());
    assert!(held_from_flags(0, raw::KEY_LEFT_SHIFT, &none).is_empty());
}

#[test]
fn a_keyboard_with_no_device_bits_is_followed_by_its_key_codes() {
    // Only the generic flag is set. The key that moved says which hand.
    let first = held_from_flags(raw::CONTROL, raw::KEY_LEFT_CONTROL, &Held::default());
    assert_eq!(first, keys(L, UP, UP, UP));
    let second = held_from_flags(raw::CONTROL | raw::SHIFT, raw::KEY_RIGHT_SHIFT, &first);
    assert_eq!(second, keys(L, UP, R, UP));
    // The left Control comes up: the event's key code is that key, the flag stays on Shift only.
    let third = held_from_flags(raw::SHIFT, raw::KEY_LEFT_CONTROL, &second);
    assert_eq!(third, keys(UP, UP, R, UP));
    // When nothing says which hand, both are marked: a sided chord does not fire on a guess.
    let unknown = held_from_flags(raw::CONTROL, raw::KEY_LEFT_SHIFT, &Held::default());
    assert_eq!(unknown, keys(LR, UP, UP, UP));
    assert!(!chord("LeftControl+LeftShift").matches(&unknown));
    assert!(chord("Control+Shift").overlaps(&chord("LeftControl+LeftShift")));
}
