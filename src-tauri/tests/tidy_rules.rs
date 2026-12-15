// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/tidy_rules.rs
// Tests the tidy rules engine, the rules table, the rules file, the rules held in the app's state, and that
// old settings files (with the removed clean-up model's fields) still load.

use std::path::PathBuf;

use echo_voice_lib::app::state::new_state;
use echo_voice_lib::settings::store::load_settings;
use echo_voice_lib::tidy::builtin::{
    builtin_rules, BUILTIN_FILLERS, BUILTIN_REPEATED, BUILTIN_SENTENCE_CASE, BUILTIN_SPACING,
};
use echo_voice_lib::tidy::engine::{apply_rules, compile_pattern};
use echo_voice_lib::tidy::ops;
use echo_voice_lib::tidy::rules::{add_hits, add_rule, delete_rule, move_rule, update_rule, validate_rule, MAX_RULES};
use echo_voice_lib::tidy::store::{load_tidy_rules, save_tidy_rules};
use echo_voice_lib::types::policy::PolicyReport;
use echo_voice_lib::types::settings::Settings;
use echo_voice_lib::types::tidy::{TidyKind, TidyRule, TidySource};
use echo_voice_lib::util::paths::paths_in;

/// 2026-12-14T03:00:00Z.
const NOW_MS: i64 = 1_797_217_200_000;

fn temp_folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("echo-voice-tidy-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn rule(id: &str, kind: TidyKind, find: &str, replace: &str) -> TidyRule {
    TidyRule { id: id.to_string(), kind, find: find.to_string(), replace: replace.to_string(), ..TidyRule::default() }
}

/// The text after one rule only.
fn once(text: &str, rule: TidyRule) -> String {
    apply_rules(text, &[rule]).text
}

fn fillers() -> TidyRule {
    builtin_rules().into_iter().find(|r| r.id == BUILTIN_FILLERS).unwrap()
}

/// All the starting rules.
fn tidy(text: &str) -> String {
    apply_rules(text, &builtin_rules()).text
}

// ---- Remove ----

#[test]
fn fillers_with_commas_leave_one_comma_between_words() {
    // A filler between two commas leaves one comma, so a pause or a list keeps its separator.
    assert_eq!(once("So, um, I think, uh, yes.", fillers()), "So, I think, yes.");
    assert_eq!(once("So, um, we should go there now", fillers()), "So, we should go there now");
    assert_eq!(once("apples, um, oranges, and pears", fillers()), "apples, oranges, and pears");
}

#[test]
fn fillers_without_commas_and_at_the_ends() {
    assert_eq!(once("We went to um the shop", fillers()), "We went to the shop");
    assert_eq!(once("We went to, um, the shop", fillers()), "We went to, the shop");
    assert_eq!(once("I uh think so", fillers()), "I think so");
    // A comma before a filler that ends the sentence goes with it.
    assert_eq!(once("It was fine, I think, well, um.", fillers()), "It was fine, I think, well.");
    assert_eq!(once("It was fine, I think, uh", fillers()), "It was fine, I think");
    assert_eq!(once("It was, um... hard to say", fillers()), "It was... hard to say");
}

#[test]
fn a_filler_at_the_start_hands_its_capital_to_the_next_word() {
    assert_eq!(once("Um, so we go", fillers()), "So we go");
    assert_eq!(once("Um, uh, so we go", fillers()), "So we go");
    assert_eq!(once("It was fine. Um, no, it was not.", fillers()), "It was fine. No, it was not.");
    // A lower-case filler leaves the case alone.
    assert_eq!(once("yes, um, no", fillers()), "yes, no");
    // The next word is not capitalised when that would damage it.
    assert_eq!(once("Um, iPhone prices fell again today", fillers()), "iPhone prices fell again today");
}

#[test]
fn a_filler_that_stood_alone_as_a_sentence_takes_its_mark() {
    assert_eq!(once("It was fine. Um. No it was not.", fillers()), "It was fine. No it was not.");
    assert_eq!(once("Um. So we go home now", fillers()), "So we go home now");
}

#[test]
fn whole_words_only_by_default() {
    assert_eq!(once("The umbrella and the album, um, are here", fillers()), "The umbrella and the album, are here");
    assert_eq!(once("Mmm that's the hummus", fillers()), "Mmm that's the hummus");
    // Turned off, any match goes.
    let mut loose = fillers();
    loose.whole_words = false;
    assert_eq!(once("umbrella", loose), "brella");
}

#[test]
fn match_case_leaves_other_cases_alone() {
    let mut exact = rule("r", TidyKind::Remove, "um", "");
    exact.match_case = true;
    assert_eq!(once("um so Um yes we can go", exact.clone()), "so Um yes we can go");
    exact.match_case = false;
    assert_eq!(once("um so UM yes we can go", exact), "so yes we can go");
}

#[test]
fn remove_takes_a_phrase_and_the_longest_first() {
    let phrases = rule("r", TidyKind::Remove, "you know, you know what, sort of", "");
    assert_eq!(once("It is, you know, a bit sort of late at night now", phrases.clone()), "It is, a bit late at night now");
    assert_eq!(once("Do you know what I mean to say about it", phrases), "Do I mean to say about it");
}

// ---- Replace and Pattern ----

#[test]
fn replace_swaps_plain_text() {
    let gonna = rule("r", TidyKind::Replace, "gonna", "going to");
    assert_eq!(once("I'm gonna go. Gonna you?", gonna.clone()), "I'm going to go. going to you?");
    // "$1" is plain text in a Replace.
    assert_eq!(once("pay five dollars", rule("r", TidyKind::Replace, "five dollars", "$5")), "pay $5");
    // Whole words: part of a longer word is left alone.
    assert_eq!(once("gonnabe", gonna.clone()), "gonnabe");
    let mut loose = gonna;
    loose.whole_words = false;
    assert_eq!(once("gonnabe", loose), "going tobe");
}

#[test]
fn pattern_uses_a_regular_expression_and_groups() {
    let percent = rule("r", TidyKind::Pattern, r"(\d+) per ?cent", "$1%");
    assert_eq!(once("Sales were up 12 per cent and costs 5 percent.", percent), "Sales were up 12% and costs 5%.");
    // The case is ignored unless matchCase is on.
    let mut exact = rule("r", TidyKind::Pattern, r"OK", "okay");
    assert_eq!(once("ok, OK", exact.clone()), "okay, okay");
    exact.match_case = true;
    assert_eq!(once("ok, OK", exact), "ok, okay");
}

#[test]
fn a_bad_or_long_pattern_is_refused_with_a_reason() {
    let bad = rule("r", TidyKind::Pattern, "(unclosed", "");
    let reason = validate_rule(&bad).unwrap_err();
    assert!(reason.starts_with("This pattern cannot be used"), "{reason}");
    assert!(compile_pattern("a(b", false).is_err());
    let long = rule("r", TidyKind::Pattern, &"a".repeat(501), "");
    assert!(validate_rule(&long).unwrap_err().contains("500"));
    assert!(validate_rule(&rule("r", TidyKind::Pattern, &"a".repeat(500), "")).is_ok());
    assert!(validate_rule(&rule("r", TidyKind::Pattern, "  ", "")).is_err());
    // A rule that got into the file anyway does nothing when it is applied.
    assert_eq!(once("keep (this", bad), "keep (this");
}

#[test]
fn remove_and_replace_need_something_to_find() {
    assert!(validate_rule(&rule("r", TidyKind::Remove, "", "")).is_err());
    assert!(validate_rule(&rule("r", TidyKind::Remove, " , , ", "")).is_err());
    assert!(validate_rule(&rule("r", TidyKind::Replace, "  ", "x")).is_err());
    assert!(validate_rule(&rule("r", TidyKind::Replace, "a", "")).is_ok());
    assert!(validate_rule(&rule("r", TidyKind::Spacing, "", "")).is_ok());
}

// ---- RepeatedWords ----

#[test]
fn repeated_words_collapse_but_the_exceptions_stay() {
    let repeats = builtin_rules().into_iter().find(|r| r.id == BUILTIN_REPEATED).unwrap();
    assert_eq!(once("I think the the plan is good", repeats.clone()), "I think the plan is good");
    assert_eq!(once("The the cat", repeats.clone()), "The cat");
    assert_eq!(once("It was very very very good", repeats.clone()), "It was very good");
    assert_eq!(once("I I think so", repeats.clone()), "I think so");
    // Real English and the listed exceptions stay.
    assert_eq!(once("He had had enough", repeats.clone()), "He had had enough");
    assert_eq!(once("I know that that is true", repeats.clone()), "I know that that is true");
    assert_eq!(once("What it is is clear", repeats.clone()), "What it is is clear");
    // A mark between them, a line break, and numbers are not a stutter.
    assert_eq!(once("No, no, it is fine", repeats.clone()), "No, no, it is fine");
    // Said on purpose (2026-12-14, maintainer): "bye bye", "so so" and "no no" stay.
    assert_eq!(once("Bye bye now", repeats.clone()), "Bye bye now");
    assert_eq!(once("it was so so good", repeats.clone()), "it was so so good");
    assert_eq!(once("no no no", repeats.clone()), "no no no");
    assert_eq!(repeats.find, "had, that, is, bye, so, no");
    assert_eq!(once("end\nend", repeats.clone()), "end\nend");
    assert_eq!(once("room 1 1 and 22", repeats.clone()), "room 1 1 and 22");
    // The exceptions are the person's to change; case matters only when asked.
    let mut own = repeats.clone();
    own.find = "so".to_string();
    assert_eq!(once("so so the the", own.clone()), "so so the");
    own.match_case = true;
    assert_eq!(once("the The", own), "the The");
}

// ---- Spacing and SentenceCase ----

#[test]
fn spacing_fixes_the_spaces_around_marks() {
    let spacing = builtin_rules().into_iter().find(|r| r.id == BUILTIN_SPACING).unwrap();
    assert_eq!(once("  Hello   world ,  how are you ?  Fine ! ", spacing.clone()), "Hello world, how are you? Fine!");
    assert_eq!(once("yes,no; maybe.So", spacing.clone()), "yes, no; maybe. So");
    assert_eq!(once("one  \ntwo", spacing.clone()), "one\ntwo");
    // What looks like a missing space but is not.
    for same in ["1,000 and 3.5", "e.g. this", "U.S.Army", "see example.com", "page?id=5", "std::vector", "at 10:30", "a .5 share", "smile :)"] {
        assert_eq!(once(same, spacing.clone()), same, "{same}");
    }
}

#[test]
fn sentence_case_capitalises_the_start_and_after_marks() {
    let case = builtin_rules().into_iter().find(|r| r.id == BUILTIN_SENTENCE_CASE).unwrap();
    assert_eq!(once("hello there. how are you? fine! ok", case.clone()), "Hello there. How are you? Fine! Ok");
    assert_eq!(once("i think i'm right, and i said so. so did i.", case.clone()), "I think I'm right, and I said so. So did I.");
    assert_eq!(once("\"quoted words\" here. (then this)", case.clone()), "\"Quoted words\" here. (Then this)");
    // Left alone: abbreviations, ellipses, brand names, addresses, lists and "i" inside things.
    for same in ["See e.g. the list", "Mr. smith came", "wait... what", "iPhone sales", "example.com is up", "Then i.e. this", "(i) first, (ii) second", "Item 3. the end"] {
        let expected = same.to_string();
        let got = once(same, case.clone());
        // Only the very first word may have changed (a capital), never what follows an abbreviation or mark.
        assert_eq!(got.chars().skip(1).collect::<String>(), expected.chars().skip(1).collect::<String>(), "{same}");
    }
    assert_eq!(once("iPhone sales", case.clone()), "iPhone sales");
    assert_eq!(once("123 go", case), "123 go");
}

#[test]
fn the_starting_rules_work_together() {
    assert_eq!(tidy("um, so i think the the plan is, uh, fine .  we go on friday ,ok"), "So I think the plan is, fine. We go on friday, ok");
    assert_eq!(tidy("Already clean text."), "Already clean text.");
}

// ---- Order, hits, the safety net ----

#[test]
fn order_matters() {
    let a = rule("a", TidyKind::Replace, "foo", "bar");
    let b = rule("b", TidyKind::Replace, "bar", "baz");
    assert_eq!(apply_rules("foo", &[a.clone(), b.clone()]).text, "baz");
    assert_eq!(apply_rules("foo", &[b, a]).text, "bar");
}

#[test]
fn a_switched_off_rule_does_nothing_and_fired_lists_the_rules_that_changed_the_text() {
    let mut off = rule("off", TidyKind::Replace, "cat", "dog");
    off.enabled = false;
    let on = rule("on", TidyKind::Replace, "mat", "rug");
    let silent = rule("silent", TidyKind::Replace, "zebra", "horse");
    let same = rule("same", TidyKind::Replace, "the", "the");
    let result = apply_rules("the cat sat on the mat and the mat", &[off, silent, same, on]);
    assert_eq!(result.text, "the cat sat on the rug and the rug");
    assert_eq!(result.fired, vec![("on".to_string(), 2)]);
}

#[test]
fn hits_add_the_fired_counts() {
    let mut rules = builtin_rules();
    let result = apply_rules("Um, so we, uh, go go home now and rest", &rules);
    assert_eq!(result.text, "So we, go home now and rest");
    assert_eq!(result.fired, vec![(BUILTIN_FILLERS.to_string(), 2), (BUILTIN_REPEATED.to_string(), 1)]);
    add_hits(&mut rules, &result.fired);
    add_hits(&mut rules, &[("gone".to_string(), 3), (BUILTIN_FILLERS.to_string(), 1)]);
    assert_eq!(rules[0].hits, 3);
    assert_eq!(rules.iter().find(|r| r.id == BUILTIN_REPEATED).unwrap().hits, 1);
    assert_eq!(rules[1].hits, 0);
}

#[test]
fn an_empty_result_stays_empty_and_there_is_no_forty_percent_net() {
    // the maintainer, 2026-12-14: "If I said 'um um um um um um' I'd expect that to be cleaned out."
    let result = apply_rules("Um, uh, hmm.", &builtin_rules());
    assert_eq!(result.text, "");
    assert_eq!(result.fired.len(), 1);
    assert_eq!(result.fired[0].0, BUILTIN_FILLERS);
    assert_eq!(apply_rules("um um um um um um", &builtin_rules()).text, "");
    assert_eq!(apply_rules("Um, uh, um.", &builtin_rules()).text, "");
    // More than 40 per cent of the words may go.
    let cut = rule("cut", TidyKind::Remove, "alpha, beta, gamma, delta, epsilon", "");
    let text = "alpha beta gamma delta epsilon one two three four five";
    let result = apply_rules(text, &[cut.clone()]);
    assert_eq!(result.text, "one two three four five");
    assert_eq!(result.fired, vec![("cut".to_string(), 5)]);
    // A text that was empty to begin with stays empty, with nothing fired.
    let empty = apply_rules("", &builtin_rules());
    assert_eq!(empty.text, "");
    assert!(empty.fired.is_empty());
}

#[test]
fn a_normal_transcript_tidies_in_a_few_milliseconds() {
    let sentence = "Um, so we went to the the shop and, uh, bought some apples ,and then i went home. ";
    let text = sentence.repeat(30);
    let rules = builtin_rules();
    let _ = apply_rules(&text, &rules);
    let started = std::time::Instant::now();
    let result = apply_rules(&text, &rules);
    let took = started.elapsed();
    println!("tidy of {} words took {:?}", text.split_whitespace().count(), took);
    assert!(!result.fired.is_empty());
    // A generous bound for a debug build; a release build takes well under 10 ms.
    assert!(took.as_millis() < 100, "took {took:?}");
}

// ---- The table: add, update, delete, move, reset ----

#[test]
fn add_gives_the_core_the_id_time_source_and_zero_hits() {
    let table = builtin_rules();
    let mine = TidyRule { id: "whatever".to_string(), hits: 9, source: TidySource::BuiltIn, ..rule("", TidyKind::Replace, "a", "b") };
    let (table, saved) = add_rule(&table, mine, TidySource::Person, NOW_MS).unwrap();
    assert_eq!(saved.id, "r-20261214T030000Z-1");
    assert_eq!(saved.created_utc, "2026-12-14T03:00:00Z");
    assert_eq!(saved.source, TidySource::Person);
    assert_eq!(saved.hits, 0);
    assert_eq!(table.last().unwrap(), &saved);
    let (_, second) = add_rule(&table, rule("", TidyKind::Replace, "c", "d"), TidySource::Mcp, NOW_MS).unwrap();
    assert_eq!(second.id, "r-20261214T030000Z-2");
    assert_eq!(second.source, TidySource::Mcp);
    // An invalid rule is not added.
    assert!(add_rule(&table, rule("", TidyKind::Pattern, "(", ""), TidySource::Person, NOW_MS).is_err());
    // The table has a limit.
    let mut full = table.clone();
    while full.len() < MAX_RULES {
        full = add_rule(&full, rule("", TidyKind::Replace, "a", "b"), TidySource::Mcp, NOW_MS).unwrap().0;
    }
    assert!(add_rule(&full, rule("", TidyKind::Replace, "a", "b"), TidySource::Mcp, NOW_MS).unwrap_err().contains("full"));
}

#[test]
fn update_keeps_id_source_hits_and_time_and_a_starting_rules_kind() {
    let mut table = builtin_rules();
    table[0].hits = 7;
    let mut changed = table[0].clone();
    changed.find = "um, uh".to_string();
    changed.enabled = false;
    changed.source = TidySource::Mcp;
    changed.hits = 0;
    let (table2, saved) = update_rule(&table, changed).unwrap();
    assert_eq!(saved.find, "um, uh");
    assert!(!saved.enabled);
    assert_eq!(saved.source, TidySource::BuiltIn);
    assert_eq!(saved.hits, 7);
    assert_eq!(table2[0], saved);
    // The kind of a starting rule cannot change.
    let mut kind = table[0].clone();
    kind.kind = TidyKind::Replace;
    assert!(update_rule(&table, kind).unwrap_err().contains("cannot change what it does"));
    // An unknown id is not an update.
    assert!(update_rule(&table, rule("nope", TidyKind::Replace, "a", "b")).is_err());
}

#[test]
fn starting_rules_cannot_be_deleted_but_others_can() {
    let (table, mine) = add_rule(&builtin_rules(), rule("", TidyKind::Replace, "a", "b"), TidySource::Person, NOW_MS).unwrap();
    let error = delete_rule(&table, BUILTIN_SPACING).unwrap_err();
    assert!(error.contains("only switched off"), "{error}");
    let after = delete_rule(&table, &mine.id).unwrap();
    assert_eq!(after, builtin_rules());
    assert!(delete_rule(&table, "nope").is_err());
}

#[test]
fn move_puts_a_rule_at_a_place_and_clamps_the_end() {
    let table = builtin_rules();
    let ids = |rules: &[TidyRule]| rules.iter().map(|r| r.id.clone()).collect::<Vec<_>>();
    let all = ids(&table);
    let without = |id: &str| all.iter().filter(|i| i.as_str() != id).cloned().collect::<Vec<_>>();
    let moved = move_rule(&table, BUILTIN_SENTENCE_CASE, 0).unwrap();
    assert_eq!(ids(&moved), [vec![BUILTIN_SENTENCE_CASE.to_string()], without(BUILTIN_SENTENCE_CASE)].concat());
    let moved = move_rule(&table, BUILTIN_FILLERS, 99).unwrap();
    assert_eq!(moved.last().unwrap().id, BUILTIN_FILLERS);
    let moved = move_rule(&table, BUILTIN_FILLERS, 2).unwrap();
    let mut want = without(BUILTIN_FILLERS);
    want.insert(2, BUILTIN_FILLERS.to_string());
    assert_eq!(ids(&moved), want);
    assert!(move_rule(&table, "nope", 0).is_err());
}

// ---- The file, and the rules held in the state ----

#[test]
fn the_file_round_trips_and_a_missing_or_bad_file_gives_the_starting_rules() {
    let folder = temp_folder("file");
    let path = folder.join("tidy-rules.json");
    assert_eq!(load_tidy_rules(&path), builtin_rules());

    let (table, _) = add_rule(&builtin_rules(), rule("", TidyKind::Pattern, r"\bfoo\b", "bar"), TidySource::Mcp, NOW_MS).unwrap();
    save_tidy_rules(&path, &table).unwrap();
    assert_eq!(load_tidy_rules(&path), table);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"wholeWords\"") && text.contains("\"createdUtc\"") && text.contains("\"kind\": \"pattern\""), "{text}");
    assert!(text.contains("\"source\": \"mcp\"") && text.contains("\"source\": \"builtIn\"") && text.contains("\"repeatedWords\""), "{text}");

    // A starting rule that is missing from the file is put back in its own place.
    let mut trimmed = table.clone();
    trimmed.remove(0);
    save_tidy_rules(&path, &trimmed).unwrap();
    let loaded = load_tidy_rules(&path);
    assert_eq!(loaded.len(), table.len());
    assert_eq!(loaded[0].id, BUILTIN_FILLERS);

    // A file that cannot be read is put aside, not written over.
    std::fs::write(&path, "{ not json").unwrap();
    assert_eq!(load_tidy_rules(&path), builtin_rules());
    assert!(folder.join("tidy-rules.json.bad").exists());
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_rule_missing_fields_in_the_file_takes_the_defaults() {
    let folder = temp_folder("sparse");
    let path = folder.join("tidy-rules.json");
    std::fs::write(&path, r#"{"rules":[{"id":"x","kind":"replace","find":"a","replace":"b"}]}"#).unwrap();
    let loaded = load_tidy_rules(&path);
    let x = loaded.iter().find(|r| r.id == "x").unwrap();
    assert!(x.enabled && x.whole_words && !x.match_case && x.hits == 0);
    assert_eq!(loaded.len(), builtin_rules().len() + 1);
    std::fs::remove_dir_all(folder).unwrap();
}

fn state_in(folder: &PathBuf) -> echo_voice_lib::app::state::AppState {
    let state = new_state(paths_in(folder.clone()), None, Settings::default(), PolicyReport::default());
    *echo_voice_lib::app::state::lock(&state.tidy_rules) = builtin_rules();
    state
}

#[test]
fn the_state_operations_save_the_file_and_hold_the_order() {
    let folder = temp_folder("ops");
    let state = state_in(&folder);
    let file = folder.join("tidy-rules.json");

    let (rules, mine) = ops::save_rule(&state, rule("new", TidyKind::Replace, "teh", "the"), TidySource::Person).unwrap();
    let n = builtin_rules().len();
    assert_eq!(rules.len(), n + 1);
    assert_ne!(mine.id, "new");
    assert_eq!(mine.source, TidySource::Person);
    assert_eq!(load_tidy_rules(&file), rules);
    // Saving with the same id changes that rule.
    let mut edit = mine.clone();
    edit.replace = "THE".to_string();
    let (rules, _) = ops::save_rule(&state, edit, TidySource::Person).unwrap();
    assert_eq!(rules.len(), n + 1);
    assert_eq!(ops::get_rule(&state, &mine.id).unwrap().replace, "THE");
    // A refused save leaves the table and the file as they were.
    assert!(ops::save_rule(&state, rule("", TidyKind::Pattern, "(", ""), TidySource::Person).is_err());
    assert_eq!(ops::list_rules(&state), rules);
    assert_eq!(load_tidy_rules(&file), rules);

    let rules = ops::move_rule_to(&state, &mine.id, 0).unwrap();
    assert_eq!(rules[0].id, mine.id);
    assert_eq!(ops::preview(&state, "teh cat").text, "THE cat");
    // The preview counts nothing.
    assert!(ops::list_rules(&state).iter().all(|r| r.hits == 0));

    ops::record_hits(&state, &[(mine.id.clone(), 2), (BUILTIN_FILLERS.to_string(), 5)]).unwrap();
    assert_eq!(ops::get_rule(&state, &mine.id).unwrap().hits, 2);
    assert_eq!(load_tidy_rules(&file).iter().find(|r| r.id == BUILTIN_FILLERS).unwrap().hits, 5);

    assert!(ops::delete_rule_by_id(&state, BUILTIN_FILLERS).is_err());
    let rules = ops::delete_rule_by_id(&state, &mine.id).unwrap();
    assert_eq!(rules.len(), n);

    // Reset keeps the person's rules, puts the starting rules back first and keeps their hit counts.
    let (_, kept) = ops::save_rule(&state, rule("", TidyKind::Remove, "like", ""), TidySource::Mcp).unwrap();
    let mut off = ops::get_rule(&state, BUILTIN_SPACING).unwrap();
    off.enabled = false;
    ops::save_rule(&state, off, TidySource::Person).unwrap();
    ops::move_rule_to(&state, BUILTIN_SENTENCE_CASE, 0).unwrap();
    let rules = ops::reset_all(&state).unwrap();
    assert_eq!(rules.len(), n + 1);
    assert!(rules[..n].iter().zip(builtin_rules()).all(|(a, b)| a.id == b.id && a.enabled == b.enabled && a.find == b.find));
    assert_eq!(rules[0].hits, 5);
    assert_eq!(rules[n], kept);
    std::fs::remove_dir_all(folder).unwrap();
}

// ---- Old settings files ----

#[test]
fn an_old_settings_file_with_the_clean_up_fields_still_loads() {
    let folder = temp_folder("old-settings");
    let path = folder.join("settings.json");
    std::fs::write(
        &path,
        r#"{"cleanupOn":true,"cleanupKeepPercent":90,"cleanupIdleSeconds":300,"maxRecordingMinutes":12,"autoPaste":false,"somethingNew":1}"#,
    )
    .unwrap();
    let settings = load_settings(&path);
    // The clean-up fields are ignored; the rest is read.
    assert_eq!(settings.max_recording_minutes, 12);
    assert!(!settings.auto_paste);
    // Tidy starts on, whatever the old switch said.
    assert!(settings.tidy_on);
    let defaults = Settings::default();
    assert!(defaults.tidy_on);

    std::fs::write(&path, r#"{"tidyOn":false}"#).unwrap();
    assert!(!load_settings(&path).tidy_on);
    std::fs::remove_dir_all(folder).unwrap();
}
