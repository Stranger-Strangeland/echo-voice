// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/handover_decide.rs
// Tests the handover decision, the toast headings, the handover text, the focus kinds and the watch window that reads a field after a paste.
use echo_voice_lib::focus::kind::{FocusKind, FocusProbe, UnknownProbe};
use echo_voice_lib::focus::watch::{edited_region, start_watch, watch_step, WatchStep};
use echo_voice_lib::output::decide::{decide_handover, handover_text, toast_heading, HandoverPlan};
use echo_voice_lib::types::status::ToastReason;
use echo_voice_lib::types::transcript::{Transcript, TranscriptMeta};

/// A transcript metadata record for the tests; only the fields the handover reads matter.
fn meta() -> TranscriptMeta {
    TranscriptMeta {
        id: "t-20261211T093015Z-01".to_string(),
        created_utc: "2026-12-11T09:30:15Z".to_string(),
        created_ms: 1_796_981_415_000,
        seconds: 3.0,
        words: 2,
        model_id: "whisper-large-v3-turbo".to_string(),
        tidied: false,
        first_line: "hello there".to_string(),
    }
}

/// A transcript whose original text is "hello there", with the given tidied text.
fn transcript(tidy: Option<&str>) -> Transcript {
    Transcript {
        meta: meta(),
        text: "hello there".to_string(),
        tidy_text: tidy.map(|t| t.to_string()),
    }
}

#[test]
fn auto_paste_off_gives_the_toast_with_auto_paste_off() {
    assert_eq!(
        decide_handover(false, FocusKind::Editable, true),
        HandoverPlan::Toast(ToastReason::AutoPasteOff)
    );
}

#[test]
fn auto_paste_on_pastes_into_an_editable_field_and_toasts_otherwise() {
    assert_eq!(decide_handover(true, FocusKind::Editable, true), HandoverPlan::Paste);
    assert_eq!(
        decide_handover(true, FocusKind::Secure, true),
        HandoverPlan::Toast(ToastReason::Password)
    );
    assert_eq!(
        decide_handover(true, FocusKind::Other, true),
        HandoverPlan::Toast(ToastReason::NoField)
    );
    assert_eq!(
        decide_handover(true, FocusKind::Unknown, true),
        HandoverPlan::Toast(ToastReason::NoField)
    );
}

#[test]
fn no_permission_gives_the_toast_with_no_permission() {
    assert_eq!(
        decide_handover(true, FocusKind::Editable, false),
        HandoverPlan::Toast(ToastReason::NoPermission)
    );
}

#[test]
fn each_toast_reason_has_its_heading() {
    assert_eq!(toast_heading(ToastReason::AutoPasteOff), "Auto-paste is off");
    assert_eq!(toast_heading(ToastReason::Password), "Not pasted into a password field");
    assert_eq!(toast_heading(ToastReason::NoField), "No text field to paste into");
    assert_eq!(
        toast_heading(ToastReason::NoPermission),
        "Echo Voice needs the Accessibility permission to paste"
    );
    assert_eq!(toast_heading(ToastReason::PasteRefused), "This app did not accept the paste");
}

#[test]
fn handover_text_gives_the_tidied_text_when_there_is_one_else_the_text() {
    // 2026-12-14: a finished sentence gets one trailing space.
    assert_eq!(handover_text(&transcript(Some("Hello."))), "Hello. ");
    assert_eq!(handover_text(&transcript(None)), "hello there");
}

#[test]
fn watch_splits_the_field_around_the_pasted_text() {
    let w = start_watch("f1", "hello there", "Dear Jo, hello there. Bye", 0)
        .expect("the pasted text is in the field");
    assert_eq!(w.prefix, "Dear Jo, ");
    assert_eq!(w.suffix, ". Bye");
}

#[test]
fn watch_is_none_when_the_pasted_text_is_not_in_the_field() {
    assert!(start_watch("f1", "bye now", "Dear Jo, hello there. Bye", 0).is_none());
}

#[test]
fn watch_continues_then_gives_the_edit_after_a_minute() {
    let w = start_watch("f1", "hello there", "Dear Jo, hello there. Bye", 0)
        .expect("the pasted text is in the field");
    let reading = "Dear Jo, hello their. Bye";
    assert!(matches!(
        watch_step(&w, 1_000, Some("f1"), Some(reading)),
        WatchStep::Continue(_)
    ));
    assert_eq!(
        watch_step(&w, 61_000, Some("f1"), Some(reading)),
        WatchStep::Done(Some("hello their".to_string()))
    );
}

#[test]
fn watch_ends_when_the_field_changes_or_the_text_is_gone() {
    // CHOICE: the case words do not say which text is given back; this test checks only that the watch is Done.
    let w = start_watch("f1", "hello there", "Dear Jo, hello there. Bye", 0)
        .expect("the pasted text is in the field");
    let reading = "Dear Jo, hello their. Bye";
    assert!(matches!(
        watch_step(&w, 1_000, Some("f2"), Some(reading)),
        WatchStep::Done(_)
    ));
    assert!(matches!(
        watch_step(&w, 1_000, Some("f1"), None),
        WatchStep::Done(_)
    ));
}

#[test]
fn edited_region_is_none_without_the_prefix_and_suffix_else_the_middle() {
    assert_eq!(edited_region("a", "z", "b c"), None);
    assert_eq!(edited_region("a ", " z", "a mid z"), Some("mid".to_string()));
}

#[test]
fn unknown_probe_reports_unknown_focus_and_permission() {
    // CHOICE: a case added for the focus kinds file, which the block lists but gives no case for.
    let probe = UnknownProbe;
    assert_eq!(probe.focus_kind(), FocusKind::Unknown);
    assert_eq!(probe.field_id(), None);
    assert_eq!(probe.field_text(), None);
    assert!(probe.permitted());
    assert!(probe.ask_permission());
}

// 2026-12-14 (maintainer): the toast copies by itself only when there is nowhere to paste.
#[test]
fn the_toast_copies_by_itself_except_for_passwords_and_auto_paste_off() {
    use echo_voice_lib::app::handover_flow::auto_copies;
    use echo_voice_lib::types::status::ToastReason;
    assert!(auto_copies(ToastReason::NoField));
    assert!(auto_copies(ToastReason::PasteRefused));
    assert!(auto_copies(ToastReason::NoPermission));
    assert!(!auto_copies(ToastReason::Password));
    assert!(!auto_copies(ToastReason::AutoPasteOff));
}

// 2026-12-14 (maintainer): one space after a finished sentence, so the next dictation does not butt up.
#[test]
fn a_finished_sentence_gets_one_trailing_space() {
    use echo_voice_lib::output::decide::with_trailing_space;
    assert_eq!(with_trailing_space("I can't remember.".into()), "I can't remember. ");
    assert_eq!(with_trailing_space("Is it?".into()), "Is it? ");
    assert_eq!(with_trailing_space("Go!".into()), "Go! ");
    assert_eq!(with_trailing_space("He said \"stop.\"".into()), "He said \"stop.\" ");
    assert_eq!(with_trailing_space("(see above.)".into()), "(see above.) ");
    assert_eq!(with_trailing_space("Done. ".into()), "Done. ");
    assert_eq!(with_trailing_space("- cups".into()), "- cups");
    assert_eq!(with_trailing_space("no stop here".into()), "no stop here");
    assert_eq!(with_trailing_space(String::new()), "");
}
