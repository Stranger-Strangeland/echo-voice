// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/engine/hint.rs
//! Builds the dictionary hint and model language passed to a speech engine before transcription.

use crate::engine::engine::HintInput;
use crate::types::dictionary::DictEntry;
use crate::types::models::HintKind;

/// The maximum number of characters in a Whisper dictionary prompt.
pub const PROMPT_MAX_CHARS: usize = 600;

/// The maximum number of dictionary words in a vocabulary hint.
pub const VOCABULARY_MAX: usize = 100;

/// Builds a prompt or vocabulary from dictionary words, most used first, and attaches the language.
pub fn build_hint(entries: &[DictEntry], hint: HintKind, language: Option<String>) -> HintInput {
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
        language,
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

/// Returns the language code Nordlyd should write in, or None to let it choose (Bokmål).
pub fn language_for(model_id: &str, choice: Option<&str>) -> Option<String> {
    if model_id != "nordlyd-asr-qwen-1.7b" {
        return None;
    }
    // transcribe.cpp 0.6 can ask Qwen3-ASR for English but has no code for Bokmål or Nynorsk, so
    // Bokmål is left to the model, which writes Norwegian unasked.
    match choice {
        Some("nb-en") => Some("en".to_string()),
        _ => None,
    }
}
