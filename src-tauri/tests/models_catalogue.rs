// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/models_catalogue.rs
// Tests that the model catalogue lists the right rows and that the download host rules allow only the named hosts.

use echo_voice_lib::models::catalogue::{
    catalogue, find_model, is_english, left_out, speech_models, DEFAULT_MODEL_ID,
};
use echo_voice_lib::models::hosts::{host_allowed, host_of, url_allowed};
use echo_voice_lib::types::models::ModelRole;

#[test]
fn catalogue_has_six_rows_and_the_first_is_the_default() {
    // 2026-12-14 (maintainer): the clean-up models (Granite Tiny and Micro) were removed; six speech models are left.
    let rows = catalogue();
    assert_eq!(rows.len(), 6);
    assert_eq!(rows[0].id, DEFAULT_MODEL_ID);
}

#[test]
fn every_row_has_a_file_and_every_address_is_allowed() {
    for row in catalogue() {
        assert!(!row.files.is_empty(), "no file for {}", row.id);
        for file in &row.files {
            assert!(url_allowed(&file.url), "address not allowed: {}", file.url);
        }
    }
}

#[test]
fn find_model_gives_kb_whisper_made_in_sweden_and_none_for_unknown() {
    let found = find_model("kb-whisper-large");
    assert!(found.is_some());
    // CHOICE: made_in starts with "Sweden" in the model table.
    assert!(found.unwrap().made_in.starts_with("Sweden"));
    assert!(find_model("nope").is_none());
}

#[test]
fn every_catalogue_model_is_a_speech_model() {
    let speech = speech_models();
    assert!(!speech.is_empty());
    assert!(speech.iter().all(|m| m.role == ModelRole::Speech));
    assert_eq!(speech.len(), catalogue().len());
    assert!(catalogue().iter().all(|m| !m.id.starts_with("granite")));
}

#[test]
fn is_english_is_true_for_whisper_false_for_kb_and_true_for_unknown() {
    assert!(is_english("whisper-large-v3-turbo"));
    assert!(!is_english("kb-whisper-large"));
    assert!(is_english("no-such-model"));
}

#[test]
fn left_out_has_two_rows_as_m1a_gives_them() {
    let rows = left_out();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].name, "Qwen3-TTS");
    assert!(!rows[0].reason.is_empty());
    assert_eq!(rows[1].name, "MERaLiON-2-10B and MERaLiON-3-10B");
    assert!(!rows[1].reason.is_empty());
}

#[test]
fn host_of_lowercases_and_drops_the_port_and_refuses_plain_http() {
    assert_eq!(
        host_of("https://HuggingFace.co:443/x"),
        Some("huggingface.co".to_string())
    );
    assert_eq!(host_of("http://huggingface.co/x"), None);
}

#[test]
fn host_allowed_accepts_the_listed_hosts_and_refuses_lookalikes() {
    assert!(host_allowed("cas-bridge.xethub.hf.co"));
    assert!(host_allowed("github.com"));
    assert!(!host_allowed("evil-huggingface.co"));
    assert!(!host_allowed("huggingface.co.example.com"));
}
