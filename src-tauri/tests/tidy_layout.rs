// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/tidy_layout.rs
// Tests the spoken layout commands (2026-12-14, maintainer), the layout starting rules, the one-time upgrade of the
// repeated-words list, and how "Type it out" splits a text into lines.

use std::path::PathBuf;

use echo_voice_lib::output::keys::type_lines;
use echo_voice_lib::tidy::builtin::{
    builtin_rules, upgrade_repeat_exceptions, with_missing_builtins, BUILTIN_FILLERS, BUILTIN_LAYOUT_BULLET,
    BUILTIN_LAYOUT_NEW_LINE, BUILTIN_LAYOUT_NUMBERED, BUILTIN_LAYOUT_PARAGRAPH, BUILTIN_LAYOUT_SUB_BULLET,
    BUILTIN_PAUSES, BUILTIN_PUNCTUATION, BUILTIN_REPEATED, BUILTIN_SAID_NUMBER, BUILTIN_SENTENCE_CASE, BUILTIN_SPACING, DEFAULT_BULLET, DEFAULT_NUMBERED,
    DEFAULT_PUNCTUATION, DEFAULT_REPEAT_EXCEPTIONS,
};
use echo_voice_lib::tidy::engine::apply_rules;
use echo_voice_lib::tidy::rules::{delete_rule, update_rule, validate_rule};
use echo_voice_lib::tidy::store::{load_tidy_rules, save_tidy_rules};
use echo_voice_lib::types::tidy::{TidyKind, TidyRule};

fn temp_folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("echo-voice-layout-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// All the starting rules, as the app applies them.
fn tidy(text: &str) -> String {
    apply_rules(text, &builtin_rules()).text
}

fn layout_rule(id: &str, find: &str, action: &str) -> TidyRule {
    TidyRule { id: id.to_string(), kind: TidyKind::Layout, find: find.to_string(), replace: action.to_string(), ..TidyRule::default() }
}

// ---- Bullets ----

#[test]
fn bullets_in_plain_speech_and_in_whispers_punctuation() {
    assert_eq!(tidy("new bullet bottles new bullet jugs new bullet cups"), "- bottles\n- jugs\n- cups");
    assert_eq!(tidy("New bullet, bottles. New bullet, jugs. New bullet, cups."), "- bottles\n- jugs\n- cups");
    // The other spoken ways.
    assert_eq!(tidy("bullet point bottles, bullet point jugs, bullet point cups"), "- bottles\n- jugs\n- cups");
    assert_eq!(tidy("Next bullet, tea. Next bullet, coffee."), "- tea\n- coffee");
    // A list after a sentence: the sentence keeps its full stop and the first word of an item keeps its case.
    assert_eq!(tidy("My list is short. New bullet, Bottles. New bullet, jugs."), "My list is short.\n- Bottles\n- jugs");
    // Case of the phrase does not matter, and a hyphen is a space.
    assert_eq!(tidy("NEW BULLET one New-Bullet two"), "- one\n- two");
    // An item loses its trailing comma too, and an empty marker is not doubled.
    assert_eq!(tidy("new bullet apples, new bullet pears,"), "- apples\n- pears");
    assert_eq!(tidy("new bullet new bullet pears"), "- pears");
    // A marker with nothing after it at the very end: Spacing takes the space at the end of the text.
    assert_eq!(tidy("Shopping list. New bullet"), "Shopping list.\n-");
}

#[test]
fn a_whole_phrase_is_needed_and_a_text_with_none_is_left_alone() {
    assert_eq!(tidy("the renewline is new bullets"), "The renewline is new bullets");
    let result = apply_rules("Nothing to see here.", &builtin_rules());
    assert_eq!(result.text, "Nothing to see here.");
    assert!(result.fired.is_empty());
}

#[test]
fn fired_counts_each_rule_that_matched() {
    let result = apply_rules("new bullet a new bullet b new line c", &builtin_rules());
    assert_eq!(result.text, "- a\n- b\nC");
    let counts: Vec<(&str, u64)> = result.fired.iter().map(|(id, n)| (id.as_str(), *n)).collect();
    assert!(counts.contains(&(BUILTIN_LAYOUT_BULLET, 2)), "{counts:?}");
    assert!(counts.contains(&(BUILTIN_LAYOUT_NEW_LINE, 1)), "{counts:?}");
}

// ---- Line breaks and paragraphs ----

#[test]
fn a_new_paragraph_and_a_new_line() {
    assert_eq!(tidy("Hello there. New paragraph. How are you?"), "Hello there.\n\nHow are you?");
    assert_eq!(tidy("this is one new paragraph this is two"), "This is one\n\nThis is two");
    assert_eq!(tidy("Dear Sam, new line, thanks for the note."), "Dear Sam\nThanks for the note.");
    // Never more than two line breaks in a row.
    assert_eq!(tidy("a new paragraph new paragraph new line b"), "A\n\nB");
    assert_eq!(tidy("a new line new line new line b"), "A\n\nB");
    // A line break and a bullet make one break, not two.
    assert_eq!(tidy("intro new line new bullet one"), "Intro\n- one");
}

// ---- Numbers ----

#[test]
fn numbered_items_count_on_and_start_again_after_any_other_line() {
    assert_eq!(tidy("new number apples new number pears new number plums"), "1. apples\n2. pears\n3. plums");
    assert_eq!(tidy("New number, apples. New number, pears."), "1. apples\n2. pears");
    // A line that is not a numbered item starts the count again.
    assert_eq!(tidy("new number a new number b new line done new number again"), "1. a\n2. b\nDone\n1. again");
    // So does a blank line, and a bullet between.
    assert_eq!(tidy("new number a new paragraph new number b"), "1. a\n\n1. b");
    assert_eq!(tidy("new number a new bullet b new number c"), "1. a\n- b\n1. c");
    // The count goes past nine.
    let mut said = String::new();
    for n in 1..=11 {
        said.push_str(&format!("new number item{n} "));
    }
    let done = tidy(&said);
    assert!(done.ends_with("\n10. item10\n11. item11"), "{done}");
}

// ---- Sub-bullets ----

#[test]
fn sub_bullets_sit_under_bullets_with_four_spaces() {
    assert_eq!(
        tidy("new bullet fruit sub bullet apple sub bullet pear new bullet veg"),
        "- fruit\n    - apple\n    - pear\n- veg"
    );
    assert_eq!(tidy("Indented bullet, one. Indented bullet, two."), "    - one\n    - two");
}

// ---- Spacing and capitals leave the layout alone ----

#[test]
fn spacing_and_sentence_case_leave_the_layout_alone() {
    let spacing = builtin_rules().into_iter().find(|r| r.id == BUILTIN_SPACING).unwrap();
    let case = builtin_rules().into_iter().find(|r| r.id == BUILTIN_SENTENCE_CASE).unwrap();
    let text = "Intro:\n- bottles\n    - jugs\n1. cups\n\nnext part";
    let result = apply_rules(text, &[spacing.clone(), case.clone()]);
    assert_eq!(result.text, "Intro:\n- bottles\n    - jugs\n1. cups\n\nNext part");
    // After a full stop a bullet's first word still keeps its case; a line after a break is a new sentence.
    assert_eq!(apply_rules("Done.\n- bottles\nnext", &[case.clone()]).text, "Done.\n- bottles\nNext");
    // Other runs of spaces at a line start are still stray spaces.
    assert_eq!(apply_rules("a\n   b", &[spacing]).text, "a\nb");
}

// ---- A known trade-off ----

#[test]
fn bullet_point_in_the_middle_of_a_sentence_is_acted_on() {
    // Known trade-off of fixed phrases (also said in the rule's note): the phrase works wherever it is said.
    assert_eq!(tidy("the main bullet point is cost"), "The main\n- is cost");
    // Switching the rule off stops it.
    let mut rules = builtin_rules();
    for rule in rules.iter_mut().filter(|r| r.id == BUILTIN_LAYOUT_BULLET) {
        rule.enabled = false;
    }
    assert_eq!(apply_rules("the main bullet point is cost", &rules).text, "The main bullet point is cost");
}

// ---- Rules: validation, starting rules, own phrases ----

#[test]
fn a_layout_rule_needs_phrases_and_one_known_action() {
    assert!(validate_rule(&layout_rule("x", "dash item", "bullet")).is_ok());
    let error = validate_rule(&layout_rule("x", "dash item", "tab")).unwrap_err();
    assert!(error.contains("lineBreak") && error.contains("subBullet"), "{error}");
    assert!(validate_rule(&layout_rule("x", "dash item", "")).is_err());
    assert!(validate_rule(&layout_rule("x", " , ", "bullet")).unwrap_err().contains("phrase"));
    // The action may have spaces around it.
    assert!(validate_rule(&layout_rule("x", "dash item", " bullet ")).is_ok());
}

#[test]
fn a_persons_own_layout_phrase_works_and_the_order_decides() {
    let mut rules = builtin_rules();
    let at = rules.iter().position(|r| r.id == BUILTIN_SPACING).unwrap();
    rules.insert(at, layout_rule("mine", "dash item", "bullet"));
    assert_eq!(apply_rules("dash item one dash item two", &rules).text, "- one\n- two");
    // A rule that says a phrase another rule says: the first (higher) rule keeps it.
    let rules = vec![layout_rule("a", "go on", "lineBreak"), layout_rule("b", "go on", "paragraph")];
    assert_eq!(apply_rules("one go on two", &rules).text, "one\ntwo");
    // A layout rule with a bad action in a hand-edited file does nothing.
    assert_eq!(apply_rules("one go on two", &[layout_rule("c", "go on", "tab")]).text, "one go on two");
}

#[test]
fn the_layout_starting_rules_are_before_spacing_and_cannot_be_deleted_or_changed_in_kind() {
    let rules = builtin_rules();
    let ids: Vec<&str> = rules.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            BUILTIN_FILLERS, BUILTIN_PAUSES, BUILTIN_REPEATED, BUILTIN_LAYOUT_NEW_LINE, BUILTIN_LAYOUT_PARAGRAPH, BUILTIN_LAYOUT_BULLET,
            BUILTIN_LAYOUT_NUMBERED, BUILTIN_SAID_NUMBER, BUILTIN_LAYOUT_SUB_BULLET, BUILTIN_PUNCTUATION, BUILTIN_SPACING, BUILTIN_SENTENCE_CASE
        ]
    );
    assert!(rules.iter().filter(|r| r.kind == TidyKind::Layout).all(|r| r.enabled && !r.note.is_empty()));
    assert!(delete_rule(&rules, BUILTIN_LAYOUT_BULLET).is_err());
    let mut changed = rules.iter().find(|r| r.id == BUILTIN_LAYOUT_BULLET).unwrap().clone();
    changed.kind = TidyKind::Remove;
    assert!(update_rule(&rules, changed).unwrap_err().contains("cannot change what it does"));
    // The phrases of a starting layout rule can be edited, as the fillers can.
    let mut edited = rules.iter().find(|r| r.id == BUILTIN_LAYOUT_BULLET).unwrap().clone();
    edited.find = "dot item".to_string();
    let (table, saved) = update_rule(&rules, edited).unwrap();
    assert_eq!(saved.find, "dot item");
    assert_eq!(apply_rules("dot item one dot item two", &table).text, "- one\n- two");
}

// ---- The file: layout rules arrive in the right place, and the repeated-words upgrade is once ----

fn old_table() -> Vec<TidyRule> {
    // What the maintainer's file held before: the four old starting rules (no layout, no punctuation) and one of his own at the end.
    let mut rules: Vec<TidyRule> = builtin_rules().into_iter().filter(|r| r.kind != TidyKind::Layout && r.kind != TidyKind::Punctuation).collect();
    for rule in rules.iter_mut().filter(|r| r.id == BUILTIN_REPEATED) {
        rule.find = "had, that, is".to_string();
    }
    let mut mine = layout_rule("r-mine", "", "");
    mine.kind = TidyKind::Replace;
    mine.find = "teh".to_string();
    mine.replace = "the".to_string();
    rules.push(mine);
    rules
}

fn write_old_file(path: &PathBuf, version: u32, rules: &[TidyRule]) {
    let file = serde_json::json!({ "version": version, "rules": rules });
    std::fs::write(path, serde_json::to_string_pretty(&file).unwrap()).unwrap();
}

#[test]
fn an_old_table_gains_the_layout_rules_before_spacing_and_the_new_repeat_list() {
    let folder = temp_folder("upgrade");
    let path = folder.join("tidy-rules.json");
    write_old_file(&path, 1, &old_table());
    let loaded = load_tidy_rules(&path);
    let ids: Vec<&str> = loaded.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            BUILTIN_FILLERS, BUILTIN_PAUSES, BUILTIN_REPEATED, BUILTIN_LAYOUT_NEW_LINE, BUILTIN_LAYOUT_PARAGRAPH, BUILTIN_LAYOUT_BULLET,
            BUILTIN_LAYOUT_NUMBERED, BUILTIN_SAID_NUMBER, BUILTIN_LAYOUT_SUB_BULLET, BUILTIN_PUNCTUATION, BUILTIN_SPACING, BUILTIN_SENTENCE_CASE, "r-mine"
        ]
    );
    assert_eq!(loaded.iter().find(|r| r.id == BUILTIN_REPEATED).unwrap().find, DEFAULT_REPEAT_EXCEPTIONS);
    assert_eq!(apply_rules("new bullet one new bullet two", &loaded).text, "- one\n- two");
    // Saving writes the new version, so the upgrade does not run again.
    save_tidy_rules(&path, &loaded).unwrap();
    assert!(std::fs::read_to_string(&path).unwrap().contains("\"version\": 3"));
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn the_old_repeat_list_is_upgraded_as_a_set_and_a_changed_list_is_left_alone() {
    let folder = temp_folder("repeat");
    let path = folder.join("tidy-rules.json");
    let with_list = |list: &str| {
        let mut rules = old_table();
        for rule in rules.iter_mut().filter(|r| r.id == BUILTIN_REPEATED) {
            rule.find = list.to_string();
        }
        rules
    };
    let repeat_find = |path: &PathBuf| load_tidy_rules(path).into_iter().find(|r| r.id == BUILTIN_REPEATED).unwrap().find;
    // The same words in another order, case and spacing are still the old default.
    write_old_file(&path, 1, &with_list("IS,  had , That"));
    assert_eq!(repeat_find(&path), DEFAULT_REPEAT_EXCEPTIONS);
    // A list the person changed stays, even one that is longer or shorter.
    write_old_file(&path, 1, &with_list("had, that"));
    assert_eq!(repeat_find(&path), "had, that");
    write_old_file(&path, 1, &with_list("had, that, is, very"));
    assert_eq!(repeat_find(&path), "had, that, is, very");
    // A file already at version 2 is not touched: a person who chose the old list again keeps it.
    write_old_file(&path, 2, &with_list("had, that, is"));
    assert_eq!(repeat_find(&path), "had, that, is");
    // The function on its own.
    let mut rules = with_list("had, that, is");
    upgrade_repeat_exceptions(&mut rules);
    assert_eq!(rules.iter().find(|r| r.id == BUILTIN_REPEATED).unwrap().find, DEFAULT_REPEAT_EXCEPTIONS);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_missing_starting_rule_goes_back_next_to_its_neighbours() {
    // Only the person's rules: the starting rules follow, in order.
    let mut mine = layout_rule("r-1", "", "");
    mine.kind = TidyKind::Replace;
    mine.find = "a".to_string();
    let loaded = with_missing_builtins(vec![mine.clone()]);
    assert_eq!(loaded.len(), builtin_rules().len() + 1);
    assert_eq!(loaded[0].id, "r-1");
    // One starting rule missing in the middle comes back in the middle.
    let mut rules = builtin_rules();
    rules.retain(|r| r.id != BUILTIN_LAYOUT_BULLET);
    let loaded = with_missing_builtins(rules);
    assert_eq!(loaded.iter().map(|r| r.id.clone()).collect::<Vec<_>>(), builtin_rules().iter().map(|r| r.id.clone()).collect::<Vec<_>>());
    // A person's own order is kept: Spacing moved to the top stays after the layout rules that come to it.
    let mut rules = old_table();
    let spacing = rules.remove(rules.iter().position(|r| r.id == BUILTIN_SPACING).unwrap());
    rules.insert(0, spacing);
    let loaded = with_missing_builtins(rules);
    assert_eq!(loaded[0].id, BUILTIN_LAYOUT_NEW_LINE);
    assert_eq!(loaded[6].id, BUILTIN_PUNCTUATION);
    assert_eq!(loaded[7].id, BUILTIN_SPACING);
    assert_eq!(loaded[8].id, BUILTIN_FILLERS);
}

// ---- Type it out ----

#[test]
fn type_it_out_splits_the_text_into_lines_so_each_break_can_be_a_shift_return() {
    assert_eq!(type_lines("one"), vec!["one"]);
    assert_eq!(type_lines("a\nb"), vec!["a", "b"]);
    assert_eq!(type_lines("a\r\nb\rc"), vec!["a", "b", "c"]);
    assert_eq!(type_lines("a\n\nb"), vec!["a", "", "b"]);
    assert_eq!(type_lines("- a\n"), vec!["- a", ""]);
    assert_eq!(type_lines(""), vec![""]);
    assert_eq!(type_lines("é\nü"), vec!["é", "ü"]);
}

// ---- A transcript that tidy emptied ----

#[test]
fn a_transcript_that_tidy_emptied_shows_what_was_said_in_the_history() {
    use echo_voice_lib::store::index::make_meta;
    let meta = make_meta("t-1", 1_797_217_200_000, 2.0, "model", "Um, uh, hmm.", Some(""));
    assert_eq!(meta.words, 0);
    assert!(meta.tidied);
    assert_eq!(meta.first_line, "Um, uh, hmm.");
    // A text that tidy changed keeps showing the tidied text.
    let meta = make_meta("t-2", 1_797_217_200_000, 2.0, "model", "Um, hello.", Some("Hello."));
    assert_eq!(meta.first_line, "Hello.");
}

// ---- Spoken numbers, "point number", "dot point" and Whisper's own spellings (2026-12-14, maintainer) ----

#[test]
fn maintainers_sentence_gives_a_numbered_list_with_a_colon_after_the_line_before() {
    let said = "Create a new numbered list, point number one, make the changes in the app, point number two, just kidding, this is just a test then,";
    assert_eq!(
        tidy(said),
        "Create a new numbered list:\n1. make the changes in the app\n2. just kidding, this is just a test then"
    );
    // Whisper's other ways of writing it.
    assert_eq!(
        tidy("Create a new numbered list. Point number 1. Make the changes in the app. Point number 2. Just kidding."),
        "Create a new numbered list.\n1. Make the changes in the app\n2. Just kidding"
    );
    assert_eq!(tidy("Point number one, apples. Point number two, pears."), "1. apples\n2. pears");
}

#[test]
fn a_spoken_number_is_taken_and_later_items_count_on_from_it() {
    assert_eq!(tidy("next number 2, Cats, next number 3, Dogs"), "2. Cats\n3. Dogs");
    assert_eq!(tidy("Pets, next number 2, Cats, next number 3, Dogs"), "Pets:\n2. Cats\n3. Dogs");
    // A word or digits, with or without a comma or full stop, from one to twenty and past.
    assert_eq!(tidy("point number five apples point number twenty pears"), "5. apples\n20. pears");
    assert_eq!(tidy("item number 12. plums item number 13, figs"), "12. plums\n13. figs");
    // An item without a number goes on from the one above; a number said wins over the count.
    assert_eq!(tidy("next number 4, a new number b point number 9, c new number d"), "4. a\n5. b\n9. c\n10. d");
    // The text before the first item keeps its own line.
    assert_eq!(tidy("Shopping. Next number 2, milk."), "Shopping.\n2. milk");
    // "2.5", "1,000", "2nd" and "one-off" are not spoken numbers.
    assert_eq!(tidy("new number 2.5 litres"), "1. 2.5 litres");
    assert_eq!(tidy("new number 1,000 dollars"), "1. 1,000 dollars");
    assert_eq!(tidy("new number 2nd place"), "1. 2nd place");
    assert_eq!(tidy("new number one-off sale"), "1. one-off sale");
    // Capitals and hyphens do not matter.
    assert_eq!(tidy("POINT-NUMBER Three, Cats"), "3. Cats");
}

#[test]
fn only_the_listed_phrases_make_a_numbered_item() {
    assert_eq!(tidy("my number one priority is cost"), "My number one priority is cost");
    assert_eq!(tidy("the number two bus is late"), "The number two bus is late");
    assert_eq!(tidy("a phone number 555 is here"), "A phone number 555 is here");
    // The new phrases are all there.
    for phrase in ["point number", "next number", "new number", "numbered point", "item number"] {
        assert_eq!(tidy(&format!("{phrase} apples")), "1. apples", "{phrase}");
    }
    let numbered = builtin_rules().into_iter().find(|r| r.id == BUILTIN_LAYOUT_NUMBERED).unwrap();
    assert_eq!(numbered.find, "point number, next number, new number, numbered point, item number");
}

#[test]
fn a_comma_before_a_list_becomes_a_colon_for_bullets_and_numbers() {
    assert_eq!(tidy("Here is the list, new bullet apples, new bullet pears"), "Here is the list:\n- apples\n- pears");
    assert_eq!(tidy("Here is the list, new number apples, new number pears"), "Here is the list:\n1. apples\n2. pears");
    assert_eq!(tidy("Here is the list, sub bullet apples"), "Here is the list:\n    - apples");
    // No comma, nothing to change; a full stop stays; a colon is not doubled.
    assert_eq!(tidy("Here is the list new bullet apples"), "Here is the list\n- apples");
    assert_eq!(tidy("Here is the list. New bullet apples"), "Here is the list.\n- apples");
    assert_eq!(tidy("Here is the list: new bullet apples"), "Here is the list:\n- apples");
    // A comma before a line break or a paragraph is still dropped, not turned into a colon.
    assert_eq!(tidy("Dear Sam, new line, thanks"), "Dear Sam\nThanks");
    // The comma between two items is dropped.
    assert_eq!(tidy("new bullet apples, new bullet pears,"), "- apples\n- pears");
}

#[test]
fn dot_point_works_in_every_form_and_the_longer_phrases_win() {
    assert_eq!(tidy("dot point apples dot point pears"), "- apples\n- pears");
    assert_eq!(tidy("Next dot point, apples. New dot point, pears."), "- apples\n- pears");
    assert_eq!(tidy("Dot-point apples DOTPOINT pears"), "- apples\n- pears");
    // One bullet for "next dot point", not "next" and then "dot point".
    assert_eq!(tidy("intro next dot point apples"), "Intro\n- apples");
    assert_eq!(tidy("intro new dot point apples"), "Intro\n- apples");
    // "bullet point" and its joined and hyphenated spellings.
    assert_eq!(tidy("bulletpoint apples bullet-point pears BULLETPOINT figs"), "- apples\n- pears\n- figs");
    let bullet = builtin_rules().into_iter().find(|r| r.id == BUILTIN_LAYOUT_BULLET).unwrap();
    assert_eq!(bullet.find, "new bullet, next bullet, bullet point, dot point, next dot point, new dot point");
}

#[test]
fn whispers_own_spellings_of_dot_point_are_matched_from_maintainers_transcript() {
    // Whisper's raw words for the maintainer's speech: it joined "dot point" and "bullet point", and wrote the spoken
    // "dot" of "next dot point" as a full stop.
    assert_eq!(
        tidy("I also say... next.point I say dotpoint rather than bulletpoint"),
        "I also say\n- I say\n- rather than\n-"
    );
    assert_eq!(tidy("next. point apples new.point pears .point figs"), "- apples\n- pears\n- figs");
    assert_eq!(tidy("Next.Point apples"), "- apples");
    // the maintainer's second raw sentence: a capital and "..." around the phrase still match, and nothing is left of the dots.
    assert_eq!(
        tidy("I say... Point number one... rather than... new number."),
        "I say\n1. rather than\n2."
    );
}

#[test]
fn a_full_stop_is_only_dot_straight_before_point() {
    // Addresses and file names are left as they are.
    assert_eq!(tidy("see example.com and notes.txt"), "See example.com and notes.txt");
    assert_eq!(tidy("the pointer is at 3.5 and v2.point release"), "The pointer is at 3.5 and v2.point release");
    assert_eq!(tidy("write next.pointer here"), "Write next.pointer here");
    // ".point" must start a word; it is not "dot point" after a letter.
    assert_eq!(tidy("file.point is here"), "file.point is here");
    // A sentence that ends with "next" and starts with "Point number" is a numbered item, not a bullet.
    assert_eq!(tidy("Say it next. Point number 2, Dogs"), "Say it next.\n2. Dogs");
    assert_eq!(tidy("Say it next. Point taken"), "Say it\n- taken");
}

#[test]
fn the_version_3_upgrade_gives_old_default_phrases_the_new_ones_once() {
    let folder = temp_folder("v3");
    let path = folder.join("tidy-rules.json");
    let set = |rules: &mut Vec<TidyRule>, id: &str, find: &str| {
        for rule in rules.iter_mut().filter(|r| r.id == id) {
            rule.find = find.to_string();
        }
    };
    // the maintainer's file at version 2: both rules hold the old phrases (in another order and case); no punctuation rule.
    let mut table: Vec<TidyRule> = builtin_rules().into_iter().filter(|r| r.id != BUILTIN_PUNCTUATION).collect();
    set(&mut table, BUILTIN_LAYOUT_NUMBERED, "Numbered point, new number,next number");
    set(&mut table, BUILTIN_LAYOUT_BULLET, "new bullet, next bullet, bullet point");
    for rule in table.iter_mut().filter(|r| r.id == BUILTIN_LAYOUT_BULLET) {
        rule.note = "Starts a bullet (- ). \"Bullet point\" counts too, so a sentence that says it in passing becomes a list item.".to_string();
        rule.hits = 7;
    }
    write_old_file(&path, 2, &table);
    let loaded = load_tidy_rules(&path);
    let find = |id: &str| loaded.iter().find(|r| r.id == id).unwrap().clone();
    assert_eq!(find(BUILTIN_LAYOUT_NUMBERED).find, DEFAULT_NUMBERED);
    assert_eq!(find(BUILTIN_LAYOUT_BULLET).find, DEFAULT_BULLET);
    assert_eq!(find(BUILTIN_LAYOUT_BULLET).hits, 7);
    assert!(find(BUILTIN_LAYOUT_BULLET).note.contains("Dot point"));
    // The punctuation rule arrives straight before Spacing, after the layout rules, with its phrases on.
    let ids: Vec<&str> = loaded.iter().map(|r| r.id.as_str()).collect();
    let spacing = ids.iter().position(|id| *id == BUILTIN_SPACING).unwrap();
    assert_eq!(ids[spacing - 1], BUILTIN_PUNCTUATION);
    assert_eq!(ids[spacing - 2], BUILTIN_LAYOUT_SUB_BULLET);
    assert!(find(BUILTIN_PUNCTUATION).enabled);
    assert_eq!(find(BUILTIN_PUNCTUATION).kind, TidyKind::Punctuation);
    assert_eq!(tidy_with(&loaded, "point number 2, a, next dot point b"), "2. a\n- b");
    // Saved at version 3.
    save_tidy_rules(&path, &loaded).unwrap();
    assert!(std::fs::read_to_string(&path).unwrap().contains("\"version\": 3"));

    // A changed phrase list is left alone, and so is a changed note.
    let mut table: Vec<TidyRule> = builtin_rules().into_iter().filter(|r| r.id != BUILTIN_PUNCTUATION).collect();
    set(&mut table, BUILTIN_LAYOUT_NUMBERED, "new number, next number, numbered point, my number");
    set(&mut table, BUILTIN_LAYOUT_BULLET, "new bullet, next bullet");
    write_old_file(&path, 2, &table);
    let loaded = load_tidy_rules(&path);
    assert_eq!(loaded.iter().find(|r| r.id == BUILTIN_LAYOUT_NUMBERED).unwrap().find, "new number, next number, numbered point, my number");
    assert_eq!(loaded.iter().find(|r| r.id == BUILTIN_LAYOUT_BULLET).unwrap().find, "new bullet, next bullet");
    // A person who chose the old list again at version 3 keeps it.
    let mut table: Vec<TidyRule> = builtin_rules();
    set(&mut table, BUILTIN_LAYOUT_BULLET, "new bullet, next bullet, bullet point");
    write_old_file(&path, 3, &table);
    assert_eq!(
        load_tidy_rules(&path).iter().find(|r| r.id == BUILTIN_LAYOUT_BULLET).unwrap().find,
        "new bullet, next bullet, bullet point"
    );
    // A changed punctuation list is left alone when the file is upgraded.
    let mut table: Vec<TidyRule> = builtin_rules();
    set(&mut table, BUILTIN_PUNCTUATION, "comma, full stop");
    write_old_file(&path, 2, &table);
    assert_eq!(load_tidy_rules(&path).iter().find(|r| r.id == BUILTIN_PUNCTUATION).unwrap().find, "comma, full stop");
    // A version 1 file gets every upgrade.
    let mut table = old_table();
    set(&mut table, BUILTIN_LAYOUT_BULLET, "bullet point, new bullet, next bullet");
    write_old_file(&path, 1, &table);
    let loaded = load_tidy_rules(&path);
    assert_eq!(loaded.iter().find(|r| r.id == BUILTIN_LAYOUT_BULLET).unwrap().find, DEFAULT_BULLET);
    assert!(loaded.iter().any(|r| r.id == BUILTIN_PUNCTUATION));
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn reset_gives_the_new_defaults_and_the_punctuation_rule() {
    use echo_voice_lib::tidy::rules::reset_rules;
    let mut table = builtin_rules();
    for rule in table.iter_mut() {
        if rule.id == BUILTIN_LAYOUT_BULLET || rule.id == BUILTIN_PUNCTUATION {
            rule.find = "x".to_string();
            rule.enabled = false;
            rule.hits = 3;
        }
    }
    table.retain(|r| r.id != BUILTIN_LAYOUT_NUMBERED);
    let reset = reset_rules(&table);
    let find = |id: &str| reset.iter().find(|r| r.id == id).unwrap().clone();
    assert_eq!(find(BUILTIN_LAYOUT_BULLET).find, DEFAULT_BULLET);
    assert_eq!(find(BUILTIN_LAYOUT_NUMBERED).find, DEFAULT_NUMBERED);
    assert_eq!(find(BUILTIN_PUNCTUATION).find, DEFAULT_PUNCTUATION);
    assert!(find(BUILTIN_PUNCTUATION).enabled);
    assert_eq!(find(BUILTIN_PUNCTUATION).hits, 3);
}

fn tidy_with(rules: &[TidyRule], text: &str) -> String {
    apply_rules(text, rules).text
}
