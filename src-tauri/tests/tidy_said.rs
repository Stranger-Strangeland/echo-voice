// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/tidy_said.rs
// Tests numbers said as list items and the dots written for pauses (2026-12-16).

use echo_voice_lib::tidy::builtin::{builtin_rules, with_missing_builtins, BUILTIN_PAUSES, BUILTIN_SAID_NUMBER};
use echo_voice_lib::tidy::engine::apply_rules;

/// All the starting rules, as the app applies them.
fn tidy(text: &str) -> String {
    apply_rules(text, &builtin_rules()).text
}

#[test]
fn the_example_that_was_asked_for() {
    assert_eq!(
        tidy("Four. Make it a durable learning to always add a ramp. And if there is none... Start general before quickly moving on."),
        "4. Make it a durable learning to always add a ramp. And if there is none start general before quickly moving on."
    );
}

#[test]
fn a_whole_dictation_with_mixed_pauses_becomes_one_list() {
    assert_eq!(
        tidy("Save learnings. One, yes. Two conditional yes. When... The answer is... not clear. Three. Discussion... is common. I like it. Four. Make it last."),
        "Save learnings.\n1. Yes\n2. Conditional yes. When the answer is not clear.\n3. Discussion is common. I like it.\n4. Make it last"
    );
}

#[test]
fn a_number_then_a_pause_starts_an_item() {
    assert_eq!(tidy("That is fine. Four. Make it last."), "That is fine.\n4. Make it last");
    assert_eq!(tidy("Four... make it last."), "4. Make it last");
    assert_eq!(tidy("Number four. Make it last."), "4. Make it last");
    assert_eq!(tidy("Um, four. Make it last."), "4. Make it last");
    assert_eq!(tidy("That is all there is... Four. Make it last."), "That is all there is.\n4. Make it last");
    assert_eq!(tidy("Yes. 4. Make it last."), "Yes.\n4. Make it last");
    assert_eq!(tidy("One, tea. Two, milk."), "1. Tea\n2. Milk");
    assert_eq!(tidy("Point number one, cats. Two. Dogs."), "1. cats\n2. Dogs");
}

#[test]
fn numbers_in_ordinary_sentences_stay() {
    for same in [
        "Two, three and four are fine.",
        "Two people came. Three of them left.",
        "One of them left. I stayed.",
        "One, however, was late.",
        "How many are there? Three. That is plenty.",
        "Testing. One. Two. Three. Testing.",
        "I want four. Make it last.",
        "It took 3.5 hours. 3:30 is fine.",
        "This one should have been 4. Item 4 in a list.",
        "One-off costs are fine.",
        "I only need one.",
    ] {
        assert_eq!(tidy(same), same);
    }
}

#[test]
fn pause_dots_go_and_the_sentence_runs_on() {
    assert_eq!(tidy("Because it... explained what the gaps were."), "Because it explained what the gaps were.");
    assert_eq!(tidy("That could be\u{2026} The user is wrong."), "That could be the user is wrong.");
    assert_eq!(tidy("I was thinking..."), "I was thinking.");
    assert_eq!(tidy("...and then we left."), "And then we left.");
    assert_eq!(tidy("Really...? Yes."), "Really? Yes.");
    assert_eq!(tidy("So... um... I think so."), "So I think so.");
    assert_eq!(tidy("It was the... the same."), "It was the same.");
    assert_eq!(tidy("It should be... Two pass durable."), "It should be two pass durable.");
    // A name, and "I", keep their capital.
    assert_eq!(tidy("I asked... Kim about it."), "I asked Kim about it.");
    assert_eq!(tidy("Because... It\u{2019}s late and... I left."), "Because it\u{2019}s late and I left.");
    // A path is not a pause, and dots asked for by name stay.
    assert_eq!(tidy("Open ../notes now."), "Open ../notes now.");
    assert_eq!(tidy("wait ellipsis what"), "Wait\u{2026} what");
}

#[test]
fn both_rules_can_be_switched_off_and_arrive_in_an_older_table() {
    let mut rules = builtin_rules();
    for rule in rules.iter_mut().filter(|r| [BUILTIN_PAUSES, BUILTIN_SAID_NUMBER].contains(&r.id.as_str())) {
        rule.enabled = false;
    }
    let text = "Four. Make it... last.";
    assert_eq!(apply_rules(text, &rules).text, text);
    let older: Vec<_> = builtin_rules().into_iter().filter(|r| ![BUILTIN_PAUSES, BUILTIN_SAID_NUMBER].contains(&r.id.as_str())).collect();
    assert_eq!(with_missing_builtins(older), builtin_rules());
}
