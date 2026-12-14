// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/models_fit_cards.rs
// Tests model memory and disk fit wording, size formatting, and catalogue cards.
use echo_voice_lib::models::cards::{build_cards, models_view};
use echo_voice_lib::models::fit::{disk_ok, fit_for, fit_words, size_words};
use echo_voice_lib::types::models::Fit;
use echo_voice_lib::types::policy::Policy;

#[test]
fn fit_for_uses_memory_share_and_unknown_total_is_easy() {
    let total = 16_000_000_000;
    assert_eq!(fit_for(4_000_000_000, total), Fit::Easy);
    assert_eq!(fit_for(6_000_000_000, total), Fit::Close);
    assert_eq!(fit_for(10_000_000_000, total), Fit::TooBig);
    assert_eq!(fit_for(10_000_000_000, 0), Fit::Easy);
}

#[test]
fn fit_words_match_the_card_labels() {
    assert_eq!(fit_words(Fit::Easy), "Fits easily");
    assert_eq!(fit_words(Fit::Close), "Fits, but close other big apps");
    assert_eq!(fit_words(Fit::TooBig), "Too big for this computer");
}

#[test]
fn disk_ok_requires_the_download_and_two_gb_margin() {
    assert!(disk_ok(1_000_000_000, 3_000_000_000));
    assert!(!disk_ok(1_000_000_000, 2_999_999_999));
}

#[test]
fn size_words_uses_decimal_mb_and_trimmed_gb() {
    assert_eq!(size_words(574_000_000), "574 MB");
    assert_eq!(size_words(1_250_000_000), "1.25 GB");
    assert_eq!(size_words(2_100_000_000), "2.1 GB");
    assert_eq!(size_words(2_000_000_000), "2 GB");
}

#[test]
fn build_cards_marks_only_whisper_large_installed_and_in_use() {
    let installed = vec!["whisper-large-v3-turbo".to_string()];
    let cards = build_cards(
        &installed,
        "whisper-large-v3-turbo",
        16_000_000_000,
        20_000_000_000,
        &Policy::default(),
        &[],
    );
    let expected_ids = [
        "whisper-large-v3-turbo",
        "cohere-transcribe-2",
        "parakeet-tdt-0.6b-v3",
        "nemotron-streaming-en-0.6b",
        "kb-whisper-large",
        "nordlyd-asr-qwen-1.7b",
    ];
    // 2026-12-14 (maintainer): the clean-up models were removed (was 8 cards).
    assert_eq!(cards.len(), 6);
    assert_eq!(
        cards.iter().map(|card| card.info.id.as_str()).collect::<Vec<_>>(),
        expected_ids
    );
    assert!(cards[0].installed);
    assert!(cards[0].in_use);
    assert!(cards[1..].iter().all(|card| !card.installed && !card.in_use));
}

#[test]
fn build_cards_disallows_models_left_out_by_policy() {
    let policy = Policy {
        models_allowed: Some(vec!["whisper-large-v3-turbo".to_string()]),
        ..Policy::default()
    };
    let installed = vec!["whisper-large-v3-turbo".to_string()];
    let cards = build_cards(
        &installed,
        "whisper-large-v3-turbo",
        16_000_000_000,
        20_000_000_000,
        &policy,
        &[],
    );
    assert!(cards[0].allowed);
    assert!(cards[1..].iter().all(|card| !card.allowed));
}

#[test]
fn models_view_carries_the_parameters_note_and_left_out_rows() {
    let cards = build_cards(
        &[],
        "",
        16_000_000_000,
        20_000_000_000,
        &Policy::default(),
        &[],
    );
    let view = models_view(cards, 16_000_000_000);
    assert_eq!(view.total_memory_bytes, 16_000_000_000);
    assert_eq!(
        view.parameters_note,
        "Parameters are the numbers a model learned. More usually means more accurate, bigger and slower."
    );
    assert_eq!(view.left_out.len(), 2);
    assert_eq!(view.left_out[0].name, "Qwen3-TTS");
    assert_eq!(view.left_out[0].made_in, "China");
    assert_eq!(
        view.left_out[0].reason,
        "Reads text aloud; it does not transcribe, so Echo Voice has no use for it."
    );
    assert_eq!(view.left_out[1].name, "MERaLiON-2-10B and MERaLiON-3-10B");
    assert_eq!(view.left_out[1].made_in, "Singapore");
    assert_eq!(
        view.left_out[1].reason,
        "They need Python, PyTorch and about 20 GB of memory, and there is no version yet that Echo Voice can run. They may be added when there is."
    );
}
