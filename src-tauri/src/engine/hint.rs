// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/engine/hint.rs
//! Builds the dictionary hint and model language prefix passed to a speech engine before transcription.

use crate::engine::engine::HintInput;
use crate::types::dictionary::DictEntry;
use crate::types::models::HintKind;

/// The maximum number of characters in a Whisper dictionary prompt.
pub const PROMPT_MAX_CHARS: usize = 600;

/// The maximum number of dictionary words in a vocabulary hint.
pub const VOCABULARY_MAX: usize = 100;

/// Builds a prompt or vocabulary from dictionary words, most used first, and attaches the prefix.
pub fn build_hint(entries: &[DictEntry], hint: HintKind, prefix: Option<String>) -> HintInput {
    let mut ordered: Vec<&DictEntry> = entries.iter().collect();
    ordered.sort_by(|a, b| {
        b.uses
            .cmp(&a.uses)
            .then_with(|| a.word.cmp(&b.word))
            .then_with(|| a.id.cmp(&b.id))
    });

    let mut result = HintInput {
        prompt: None,
        vocabulary: Vec::new(),
        prefix,
    };

    match hint {
        HintKind::None => {}
        HintKind::Prompt => {
            let mut prompt = String::new();
            for entry in ordered {
                let word = entry.word.trim();
                if word.is_empty() {
                    continue;
                }
                let separator_chars = if prompt.is_empty() { 0 } else { 2 };
                // CHOICE: A word that cannot fit whole is left out rather than cut in half.
                if prompt.chars().count() + separator_chars + word.chars().count()
                    > PROMPT_MAX_CHARS
                {
                    continue;
                }
                if !prompt.is_empty() {
                    prompt.push_str(", ");
                }
                prompt.push_str(word);
            }
            if !prompt.is_empty() {
                result.prompt = Some(prompt);
            }
        }
        HintKind::Vocabulary => {
            result.vocabulary = ordered
                .into_iter()
                .map(|entry| entry.word.trim().to_string())
                .filter(|word| !word.is_empty())
                .take(VOCABULARY_MAX)
                .collect();
        }
    }

    result
}

/// Returns Nordlyd's transcript prefix for its language, defaulting to Norwegian Bokmal.
pub fn prefix_for(model_id: &str, language: Option<&str>) -> Option<String> {
    if model_id != "nordlyd-asr-qwen-1.7b" {
        return None;
    }
    let prefix = match language.unwrap_or("nb") {
        "nb" => "language Norwegian",
        "nn" => "language Norwegian Nynorsk",
        "nb-en" => "language English",
        // Design note: the design gives prefixes only for nb, nn and nb-en; an unknown choice uses nb.
        _ => "language Norwegian",
    };
    Some(prefix.to_string())
}
