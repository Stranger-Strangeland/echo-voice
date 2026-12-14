// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/learn_alike.rs
// Tests the sound key and the mishearing test that decide which corrections Echo Voice learns.

use echo_voice_lib::learn::alike::{is_mishearing, LETTERS_ALIKE_MIN, MAX_WORDS};
use echo_voice_lib::learn::soundkey::sound_key;

/// The thirty pairs that count as a mishearing (heard, word).
const COUNT: [(&str, &str); 30] = [
    ("color tron", "Colortron"),
    ("woolly moo loo", "Woolloomooloo"),
    ("para matta", "Parramatta"),
    ("two woomba", "Toowoomba"),
    ("cat oomba", "Katoomba"),
    ("walkie talkie", "Walkie-Talkie"),
    ("cubernetties", "Kubernetes"),
    ("road train", "ROADTRAIN"),
    ("jem's", "Gems"),
    ("ridge lines", "Ridgelines"),
    ("center link", "Centrelink"),
    ("wogga wogga", "Wagga Wagga"),
    ("canberra's", "Canberra"),
    ("bond eye", "Bondi"),
    ("mel bin", "Melbourne"),
    ("brizbin", "Brisbane"),
    ("ulu roo", "Uluru"),
    ("kozzy oscar", "Kosciuszko"),
    ("wool worths", "Woolworths"),
    ("tasmania's", "Tasmanian"),
    ("neff", "Nev"),
    ("sydney harbah", "Sydney Harbour"),
    ("tranche", "Transcribe"),
    ("lama", "llama"),
    ("wisp her", "Whisper"),
    ("o auth", "OAuth"),
    ("dee bian", "Debian"),
    ("lin ux", "Linux"),
    ("air vo", "arvo"),
    ("serve oh", "servo"),
];

/// The thirty pairs that do not count as a mishearing.
const DO_NOT_COUNT: [(&str, &str); 30] = [
    ("big", "large"),
    ("happy", "glad"),
    ("car", "automobile"),
    ("quickly", "fast"),
    ("meeting", "catch-up"),
    ("Monday", "Thursday"),
    ("yes", "no"),
    ("send it", "email it to them"),
    ("the report", "our findings so far"),
    ("dog", "puppy"),
    ("buy", "purchase"),
    ("start", "begin"),
    ("house", "apartment"),
    ("small", "tiny"),
    ("cheap", "inexpensive"),
    ("cold", "freezing"),
    ("phone", "mobile"),
    ("talk", "speak"),
    ("job", "position"),
    ("idea", "concept"),
    ("plan", "strategy"),
    ("fix", "repair"),
    ("rain", "showers"),
    ("road", "street"),
    ("money", "funds"),
    ("one two three four", "1234"),
    ("Hello", "hello"),
    ("today,", "today"),
    ("the", "a"),
    ("went", "walked"),
];

#[test]
fn sound_key_of_color_tron_and_colortron_is_klrtrn() {
    assert_eq!(sound_key("color tron"), "KLRTRN");
    assert_eq!(sound_key("Colortron"), "KLRTRN");
}

#[test]
fn sound_key_of_big_and_large() {
    assert_eq!(sound_key("big"), "BG");
    assert_eq!(sound_key("large"), "LRG");
}

#[test]
fn sound_key_of_three_more_texts() {
    assert_eq!(sound_key("ridge lines"), "RJLNS");
    assert_eq!(sound_key("wool worths"), "WLWR0S");
    assert_eq!(sound_key("lin ux"), "LNKS");
}

#[test]
fn every_pair_that_counts_is_a_mishearing() {
    for (heard, word) in COUNT.iter() {
        assert!(
            is_mishearing(heard, word),
            "expected a mishearing: {:?} -> {:?}",
            heard,
            word
        );
    }
}

#[test]
fn every_pair_that_does_not_count_is_not_a_mishearing() {
    for (heard, word) in DO_NOT_COUNT.iter() {
        assert!(
            !is_mishearing(heard, word),
            "expected not a mishearing: {:?} -> {:?}",
            heard,
            word
        );
    }
}

#[test]
fn limits_are_max_words_three_and_letters_alike_min_half() {
    assert_eq!(MAX_WORDS, 3);
    // CHOICE: compared through a product so the f32 constant is read without a cast helper.
    assert_eq!(LETTERS_ALIKE_MIN, 0.5);
}
