// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/types/tidy.rs
//! The tidy rules and the result of applying them, as they are saved in `tidy-rules.json` and cross into the window.
//!
//! Added 2026-12-14 (maintainer): the clean-up model was removed, and a small deterministic tidy with a rules
//! table the person can tune took its place. Later, apps connected through MCP can add rules too.
use serde::{Deserialize, Serialize};

/// What a rule does. The window sends these as "remove", "replace", "pattern", "repeatedWords",
/// "layout", "punctuation", "spacing" and "sentenceCase".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TidyKind {
    /// Removes each word or phrase listed in `find` (comma-separated, such as "um, uh, er") and tidies
    /// the commas and spaces left behind.
    Remove,
    /// Replaces `find` with `replace`, both plain text.
    Replace,
    /// `find` is a regular expression (regex crate syntax); `replace` may use $1 and so on.
    Pattern,
    /// Collapses a word said twice in a row. `find` lists the words that may repeat ("had, that, is").
    RepeatedWords,
    /// Spoken layout commands (2026-12-14, maintainer). `find` lists the phrases that are said, separated by commas
    /// ("new bullet, next bullet"); `replace` holds one layout action: "lineBreak", "paragraph", "bullet",
    /// "numbered", "subBullet", "saidNumber" or "joinPauses" (see `tidy/layout.rs` and `tidy/said.rs`). Whole
    /// phrases only, capital letters ignored.
    Layout,
    /// Spoken punctuation (2026-12-14, maintainer): "comma", "full stop", "question mark" and the like become the
    /// mark. `find` lists the phrases said (comma-separated). With `replace` empty each phrase gives its own
    /// standard mark; with a mark in `replace` every phrase of the rule gives that mark ("tilde" and "~").
    /// "dot" and "period" are not standard phrases (see `tidy/punctuation.rs`).
    Punctuation,
    /// Fixed: collapses double spaces, keeps spaces out from before , . ; : ? ! and puts one after them.
    Spacing,
    /// Fixed: capital letters at the start and after . ? !, and a lone "i" becomes "I".
    SentenceCase,
}

/// Who made a rule. Sent as "builtIn", "person" or "mcp".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TidySource {
    /// One of the starting rules.
    BuiltIn,
    /// Made in the window by the person.
    Person,
    /// Added by an app connected through MCP.
    Mcp,
}

/// One row of the rules table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TidyRule {
    /// A stable id: "r-<compact UTC time>-<n>" for rules made later, "builtin-..." for the starting rules.
    pub id: String,
    /// Whether the rule is applied.
    pub enabled: bool,
    pub kind: TidyKind,
    /// Depends on the kind: the words to remove, the text to find, or the regular expression.
    pub find: String,
    /// What a Replace or Pattern puts in place of `find`; for a Layout rule, its action ("bullet" and so on).
    pub replace: String,
    /// Match whole words only (Remove and Replace). A Pattern writes its own word edges.
    pub whole_words: bool,
    /// Match capital letters exactly. Off means "Um" and "um" are the same.
    pub match_case: bool,
    /// Why the rule exists, shown in the table.
    pub note: String,
    pub source: TidySource,
    /// How many changes the rule has made in all: a rule that removes three words from one
    /// transcript adds 3. Counted only when the tidied text was used.
    pub hits: u64,
    /// When the rule was made, UTC with a trailing Z.
    pub created_utc: String,
}

impl Default for TidyRule {
    fn default() -> Self {
        TidyRule {
            id: String::new(),
            enabled: true,
            kind: TidyKind::Replace,
            find: String::new(),
            replace: String::new(),
            whole_words: true,
            match_case: false,
            note: String::new(),
            source: TidySource::Person,
            hits: 0,
            created_utc: String::new(),
        }
    }
}

/// `tidy-rules.json`: a version and the rules in the order they apply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TidyFile {
    pub version: u32,
    pub rules: Vec<TidyRule>,
}

impl Default for TidyFile {
    fn default() -> Self {
        TidyFile { version: 1, rules: Vec::new() }
    }
}

/// What applying the rules to a text gave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TidyResult {
    /// The tidied text. It may be empty: a transcript that was only fillers has nothing left (2026-12-14,
    /// the maintainer: no 40 per cent safety net, and no fall back to the original for an empty result).
    pub text: String,
    /// For each rule that changed the text: its id and how many changes it made, in table order.
    pub fired: Vec<(String, u64)>,
}
