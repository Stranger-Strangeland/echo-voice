// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/types/transcript.rs
//! The shared types for a finished transcript, its text, and how it was handed over.
use serde::{Deserialize, Serialize};

/// One finished transcript as listed in `index.jsonl`, one JSON object per line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptMeta {
    /// "t-" then the UTC time as 20261211T093015Z, "-", and a two-digit sequence number: "t-20261211T093015Z-01".
    pub id: String,
    /// UTC with a trailing Z: "2026-12-11T09:30:15Z".
    pub created_utc: String,
    /// Milliseconds since 1970-01-01 UTC.
    pub created_ms: i64,
    /// Length of the audio in seconds.
    pub seconds: f32,
    /// Words in the text the person sees (the tidied text when there is one).
    pub words: u32,
    /// The id of the speech model that made the text.
    pub model_id: String,
    /// True when the tidied text (made by the tidy rules) is the one the person sees.
    pub tidied: bool,
    /// The first 80 characters of the text the person sees, on one line.
    pub first_line: String,
}

/// A transcript with its text: `<id>.txt` holds `text`; `<id>.tidy.txt` holds `tidy_text` when there is one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transcript {
    /// The details of the transcript, as listed in the index.
    pub meta: TranscriptMeta,
    /// The speech model's text after the dictionary and spelling.
    pub text: String,
    /// The tidy rules' text, when they changed the text and the safety net let it stand.
    pub tidy_text: Option<String>,
}

/// How a finished transcript was handed over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Handover {
    Pasted,
    Typed,
    Toast,
    Nothing,
}
