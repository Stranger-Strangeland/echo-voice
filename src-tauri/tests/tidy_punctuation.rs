// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/tidy_punctuation.rs
// Tests spoken punctuation (2026-12-14, maintainer): "comma", "full stop", "question mark" and the rest become marks;
// "dot" and "period" never do; Whisper's own marks around the spoken words are never doubled.

use echo_voice_lib::tidy::builtin::{builtin_rules, BUILTIN_PUNCTUATION, DEFAULT_PUNCTUATION};
use echo_voice_lib::tidy::engine::apply_rules;
use echo_voice_lib::tidy::rules::{add_rule, update_rule, validate_rule};
use echo_voice_lib::types::tidy::{TidyKind, TidyRule, TidySource};

/// All the starting rules, as the app applies them.
fn tidy(text: &str) -> String {
    apply_rules(text, &builtin_rules()).text
}

/// Only the punctuation starting rule, so the text is not changed by capitals and spacing.
fn marks(text: &str) -> String {
    let rule = builtin_rules().into_iter().find(|r| r.id == BUILTIN_PUNCTUATION).unwrap();
    apply_rules(text, &[rule]).text
}

fn own(find: &str, mark: &str) -> TidyRule {
    TidyRule { id: "r-own".to_string(), kind: TidyKind::Punctuation, find: find.to_string(), replace: mark.to_string(), source: TidySource::Person, ..TidyRule::default() }
}

#[test]
fn each_standard_phrase_gives_its_mark() {
    assert_eq!(marks("hello full stop"), "hello.");
    assert_eq!(marks("hello comma world"), "hello, world");
    assert_eq!(marks("is it ready question mark"), "is it ready?");
    assert_eq!(marks("wow exclamation mark"), "wow!");
    assert_eq!(marks("wow exclamation point"), "wow!");
    assert_eq!(marks("note colon this"), "note: this");
    assert_eq!(marks("one semicolon two"), "one; two");
    assert_eq!(marks("one semi colon two"), "one; two");
    assert_eq!(marks("open bracket see above close bracket"), "(see above)");
    assert_eq!(marks("he said open quote hello close quote"), "he said \"hello\"");
    assert_eq!(marks("wait ellipsis then"), "wait… then");
    // Capitals, hyphens and extra spaces do not matter.
    assert_eq!(marks("Hello COMMA world FULL-STOP"), "Hello, world.");
    assert_eq!(marks("a  full   stop b"), "a. b");
}

#[test]
fn whispers_own_marks_around_the_spoken_word_are_removed() {
    assert_eq!(marks("hello, comma, world"), "hello, world");
    assert_eq!(marks("hello comma world"), "hello, world");
    assert_eq!(marks("hello. Comma. world"), "hello, world");
    assert_eq!(marks("Is it ready? Question mark."), "Is it ready?");
    assert_eq!(marks("is it ready, question mark."), "is it ready?");
    assert_eq!(marks("It is done. Full stop."), "It is done.");
    assert_eq!(marks("one, semicolon, two"), "one; two");
    assert_eq!(marks("a, colon, b"), "a: b");
    // Never doubled or mixed.
    for said in ["hello comma", "hello, comma", "hello, comma,", "hello comma.", "Hello. Comma,"] {
        assert_eq!(marks(said), "hello,".replace("hello", &said[..5]), "{said}");
    }
    // Before an opening mark the words' own punctuation stays; after a closing bracket Whisper's mark stays.
    assert_eq!(marks("see, open bracket, the plan, close bracket. Then"), "see, (the plan). Then");
    assert_eq!(marks("see open bracket the plan close bracket, then"), "see (the plan), then");
    // A capitalised spoken phrase at the start of a sentence, as Whisper writes it.
    assert_eq!(marks("Ready. Full stop. Next one"), "Ready. Next one");
    assert_eq!(marks("Ready? Question mark. Yes. Exclamation mark!"), "Ready? Yes!");
}

#[test]
fn sentence_case_and_spacing_work_after_the_marks() {
    assert_eq!(tidy("hello comma world full stop how are you question mark"), "Hello, world. How are you?");
    assert_eq!(tidy("it is done exclamation mark now go"), "It is done! Now go");
    assert_eq!(tidy("is it ready? Question mark. yes it is full stop"), "Is it ready? Yes it is.");
    // A mark on its own line, and after a layout break.
    assert_eq!(tidy("my list colon new bullet apples new bullet pears full stop"), "My list:\n- apples\n- pears.");
}

#[test]
fn dot_and_period_are_never_turned_into_a_mark() {
    assert_eq!(tidy("a dot here and a period of time"), "A dot here and a period of time");
    assert_eq!(tidy("the dot com address"), "The dot com address");
    assert_eq!(tidy("for a period of ten days"), "For a period of ten days");
    // Neither is in the standard phrases, and a person who adds one to the rule changes nothing.
    assert!(!DEFAULT_PUNCTUATION.contains("dot") && !DEFAULT_PUNCTUATION.contains("period"));
    let mut rule = builtin_rules().into_iter().find(|r| r.id == BUILTIN_PUNCTUATION).unwrap();
    rule.find = format!("{DEFAULT_PUNCTUATION}, dot, period");
    assert_eq!(apply_rules("a dot and a period", &[rule]).text, "a dot and a period");
    // The note says so.
    let note = builtin_rules().into_iter().find(|r| r.id == BUILTIN_PUNCTUATION).unwrap().note;
    assert!(note.contains("Dot") && note.contains("period") && note.contains("colon"), "{note}");
}

#[test]
fn whole_words_only_and_text_with_no_phrase_is_untouched() {
    assert_eq!(marks("the commas and the colonel and semicolons"), "the commas and the colonel and semicolons");
    assert_eq!(marks("a comma-separated list"), "a comma-separated list");
    let result = apply_rules("Nothing to change here.", &builtin_rules());
    assert_eq!(result.text, "Nothing to change here.");
    assert!(result.fired.is_empty());
    // Counted on the rule.
    let result = apply_rules("a comma b full stop", &builtin_rules());
    assert!(result.fired.contains(&(BUILTIN_PUNCTUATION.to_string(), 2)), "{:?}", result.fired);
}

#[test]
fn the_rule_can_be_switched_off_and_its_phrases_edited() {
    let mut rules = builtin_rules();
    for rule in rules.iter_mut().filter(|r| r.id == BUILTIN_PUNCTUATION) {
        rule.enabled = false;
    }
    assert_eq!(apply_rules("a comma b", &rules).text, "A comma b");
    // Only the phrases left in the list act.
    let mut rules = builtin_rules();
    let (table, saved) = {
        let mut edited = rules.iter().find(|r| r.id == BUILTIN_PUNCTUATION).unwrap().clone();
        edited.find = "full stop, question mark".to_string();
        update_rule(&rules, edited).unwrap()
    };
    rules = table;
    assert_eq!(saved.find, "full stop, question mark");
    assert_eq!(apply_rules("a comma b full stop", &rules).text, "A comma b.");
    // The rule sits after the layout rules and before Spacing, and its kind cannot change.
    let ids: Vec<&str> = rules.iter().map(|r| r.id.as_str()).collect();
    let at = ids.iter().position(|id| *id == BUILTIN_PUNCTUATION).unwrap();
    assert_eq!(ids[at + 1], "builtin-spacing");
    assert_eq!(ids[at - 1], "builtin-layout-sub-bullet");
    let mut changed = rules[at].clone();
    changed.kind = TidyKind::Remove;
    assert!(update_rule(&rules, changed).unwrap_err().contains("cannot change what it does"));
}

#[test]
fn a_person_can_add_a_spoken_mark_with_the_mark_in_the_replace_box() {
    let (table, rule) = add_rule(&builtin_rules(), own("tilde", "~"), TidySource::Person, 1_797_217_200_000).unwrap();
    assert_eq!(rule.kind, TidyKind::Punctuation);
    assert_eq!(apply_rules("go home tilde slash docs", &table).text, "Go home~ slash docs");
    // Several phrases, one mark; an opening mark has no space after it.
    let rules = vec![own("hash tag, hashtag", "#")];
    assert_eq!(apply_rules("use hashtag now", &rules).text, "use# now");
    let rules = vec![own("open brace", "{"), { let mut r = own("close brace", "}"); r.id = "r-2".to_string(); r }];
    assert_eq!(apply_rules("set open brace x close brace now", &rules).text, "set {x} now");
    // A person who wants "stop" as a full stop can say so.
    assert_eq!(apply_rules("done stop next", &[own("stop", ".")]).text, "done. next");
}

#[test]
fn a_punctuation_rule_needs_a_phrase_and_a_mark_or_a_standard_phrase() {
    assert!(validate_rule(&own("tilde", "~")).is_ok());
    assert!(validate_rule(&own("comma, colon", "")).is_ok());
    let error = validate_rule(&own("tilde", "")).unwrap_err();
    assert!(error.contains("Replace"), "{error}");
    // "dot" and "period" have no standard mark, so with no mark they are refused.
    assert!(validate_rule(&own("dot, period", "")).is_err());
    assert!(validate_rule(&own(" , ", "~")).unwrap_err().contains("phrase"));
    assert!(add_rule(&builtin_rules(), own("tilde", ""), TidySource::Mcp, 1).is_err());
}
