// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/types/dictionary.rs
//! The dictionary's word entries, the correction pairs it learns from, and the files that hold them.

use serde::{Deserialize, Serialize};

/// Where a dictionary entry came from: typed by the person, learned from a correction, set by the organisation, or from the starter list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EntrySource {
    You,
    Learned,
    Organisation,
    Starter,
}

/// One word in the dictionary, with the mistakes the model makes for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DictEntry {
    /// "w-1", "w-2" and so on; organisation entries "org-1" and so on.
    pub id: String,
    /// The word as it should be written.
    pub word: String,
    /// What the model writes by mistake, lower case.
    pub heard_as: Vec<String>,
    pub source: EntrySource,
    pub uses: u32,
    pub added_utc: String,
}

/// `dictionary.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DictionaryFile {
    pub version: u32,
    pub entries: Vec<DictEntry>,
    /// Keys "heard->word" (lower case) the person deleted after they were learned; never learned again.
    pub blocked: Vec<String>,
}

impl Default for DictionaryFile {
    fn default() -> Self {
        DictionaryFile { version: 1, entries: Vec::new(), blocked: Vec::new() }
    }
}

/// A correction pair: what the model wrote, and what the person changed it to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorrectionPair {
    /// Lower case.
    pub heard: String,
    /// As the person wrote it.
    pub word: String,
    pub count: u32,
    pub last_ms: i64,
}

/// `pairs.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PairsFile {
    pub version: u32,
    pub pairs: Vec<CorrectionPair>,
}

impl Default for PairsFile {
    fn default() -> Self {
        PairsFile { version: 1, pairs: Vec::new() }
    }
}

/// A word just learned, for the "Learned: <word>" note with Undo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LearnedNote {
    pub entry_id: String,
    pub word: String,
    pub heard: String,
}
