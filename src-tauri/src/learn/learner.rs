// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/learn/learner.rs
//! Learns dictionary words from the person's corrections, and undoes a learned word.

use crate::dictionary::entries::{add_word, blocked_key, delete_entry};
use crate::learn::alike::is_mishearing;
use crate::learn::diff::changed_runs;
use crate::learn::pairs::{ready_pairs, record_pairs, remove_pair};
use crate::types::dictionary::{DictionaryFile, EntrySource, LearnedNote, PairsFile};

/// What one edit taught: the new dictionary, the new pairs, and the words just learned.
#[derive(Debug, Clone, PartialEq)]
pub struct LearnResult {
    /// The dictionary after the edit, with any new Learned entries.
    pub dictionary: DictionaryFile,
    /// The pairs after the edit: counted, and with learned pairs removed.
    pub pairs: PairsFile,
    /// One note per word learned by this edit, for the "Learned: <word>" notice with Undo.
    pub learned: Vec<LearnedNote>,
}

/// Takes one edit of a transcript against its original, counts the correction pairs,
/// and learns every pair that has now been seen often enough.
pub fn learn_from_edit(
    dictionary: &DictionaryFile,
    pairs: &PairsFile,
    original: &str,
    edited: &str,
    learn_after: u32,
    now_ms: i64,
    now_utc: &str,
) -> LearnResult {
    // The changed runs of the two texts, in text order.
    let runs = changed_runs(original, edited);
    // Keep only the runs that look like a mishearing, not a rewrite.
    let accepted: Vec<(String, String)> = runs
        .into_iter()
        .filter(|(heard, word)| is_mishearing(heard, word))
        .collect();
    // Count each accepted pair in pairs.json.
    let counted = record_pairs(pairs, &accepted, now_ms);
    // The pairs whose count has reached learn_after, and whose keys are not blocked.
    let ready = ready_pairs(&counted, learn_after, &dictionary.blocked);
    let mut next_dictionary = dictionary.clone();
    let mut next_pairs = counted;
    let mut learned = Vec::new();
    for pair in ready {
        // The word joins the dictionary as a Learned entry with that heard-as text.
        match add_word(
            &next_dictionary,
            &pair.word,
            Some(&pair.heard),
            EntrySource::Learned,
            now_utc,
        ) {
            Ok((with_entry, entry)) => {
                next_dictionary = with_entry;
                learned.push(LearnedNote {
                    entry_id: entry.id,
                    word: entry.word,
                    heard: pair.heard.clone(),
                });
                // A learned pair is removed from the pairs.
                next_pairs = remove_pair(&next_pairs, &pair.heard, &pair.word);
            }
            Err(_) => {
                // CHOICE: a pair the dictionary refuses (for example an empty word) stays
                // in pairs.json, so it can be learned once it is corrected again.
            }
        }
    }
    LearnResult { dictionary: next_dictionary, pairs: next_pairs, learned }
}

/// Undoes a learned word: deletes the entry and blocks its keys, so the
/// same pair is never learned again.
pub fn undo_learned(dictionary: &DictionaryFile, entry_id: &str) -> Result<DictionaryFile, String> {
    let entry = match dictionary.entries.iter().find(|e| e.id == entry_id) {
        Some(found) => found,
        None => return Err("That word is no longer in the dictionary.".to_string()),
    };
    let heard_list = entry.heard_as.clone();
    let word = entry.word.clone();
    let without = delete_entry(dictionary, entry_id)?;
    let mut result = without;
    for heard in heard_list {
        let key = blocked_key(&heard, &word);
        if !result.blocked.contains(&key) {
            result.blocked.push(key);
        }
    }
    Ok(result)
}
