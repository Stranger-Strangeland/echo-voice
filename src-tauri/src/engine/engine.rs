// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/engine/engine.rs
//! Defines the shared speech engine interface and the dictionary hints supplied to it.

/// Dictionary and language guidance for one speech recognition run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HintInput {
    /// Prompt text for engines that accept a context prompt.
    pub prompt: Option<String>,
    /// Dictionary words for engines that accept a restricted vocabulary.
    pub vocabulary: Vec<String>,
    /// The language code the model should write in, when it is not left to the model.
    pub language: Option<String>,
}

/// A speech recognition runtime that can transcribe pieces or a live stream.
pub trait SpeechEngine: Send {
    /// Transcribes one complete piece of 16 kHz mono audio.
    fn transcribe(&mut self, pcm: &[f32], hint: &HintInput) -> Result<String, String>;

    /// Reports whether this engine accepts audio as a live stream.
    fn streams(&self) -> bool;

    /// Starts a live stream with the supplied hints.
    fn stream_start(&mut self, hint: &HintInput) -> Result<(), String>;

    /// Adds audio to the live stream and returns its committed text so far.
    fn stream_feed(&mut self, pcm: &[f32]) -> Result<String, String>;

    /// Ends the live stream and returns its final text.
    fn stream_finish(&mut self) -> Result<String, String>;
}
