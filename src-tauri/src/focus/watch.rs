// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/focus/watch.rs
//! The pure state of the watch window, which follows a pasted text in another app's field and picks out the person's edit.

/// How long a watch runs, in milliseconds: 60 seconds from its start.
pub const WATCH_MS: i64 = 60_000;

/// A watch in progress: the field that was pasted into, the split around the pasted text, and the newest text read.
#[derive(Debug, Clone, PartialEq)]
pub struct Watch {
    /// The focused field's id, which stays the same while the focus stays in that field.
    pub field_id: String,
    /// The text that was pasted.
    pub pasted: String,
    /// The field text before the pasted text's last occurrence.
    pub prefix: String,
    /// The field text after the pasted text's last occurrence.
    pub suffix: String,
    /// When the watch started, in milliseconds since 1970-01-01 UTC.
    pub started_ms: i64,
    /// The newest field text read while the field id stayed the same.
    pub last_text: String,
}

/// What one reading of the field gives back: keep watching, or stop and hand over the edit.
#[derive(Debug, Clone, PartialEq)]
pub enum WatchStep {
    /// The watch goes on, with this state.
    Continue(Watch),
    /// The watch has ended: the edited text when one was found and it differs from the pasted text, otherwise None.
    Done(Option<String>),
}

/// Starts a watch by splitting the field text at the pasted text's last occurrence; None when the pasted text is not in the field text.
pub fn start_watch(field_id: &str, pasted: &str, field_text: &str, now_ms: i64) -> Option<Watch> {
    // CHOICE: an empty pasted text is found at the end, as rfind says, so the watch still starts.
    let at = field_text.rfind(pasted)?;
    Some(Watch {
        field_id: field_id.to_string(),
        pasted: pasted.to_string(),
        prefix: field_text[..at].to_string(),
        suffix: field_text[at + pasted.len()..].to_string(),
        started_ms: now_ms,
        last_text: field_text.to_string(),
    })
}

/// Takes one reading of the field: the watch ends when the reading has no id or no text (the focus left, or the field is not Editable), when the field id has changed, or when `WATCH_MS` has passed.
pub fn watch_step(watch: &Watch, now_ms: i64, field_id: Option<&str>, field_text: Option<&str>) -> WatchStep {
    let (id, text) = match (field_id, field_text) {
        (Some(id), Some(text)) => (id, text),
        // A reading with no id or no text means the focus left the field.
        _ => return finish(watch),
    };
    if watch.field_id.as_str() != id {
        return finish(watch);
    }
    let mut next = watch.clone();
    next.last_text = text.to_string();
    // CHOICE: a good reading that arrives as the 60 seconds end still counts as the last text read.
    if now_ms.saturating_sub(watch.started_ms) >= WATCH_MS {
        return finish(&next);
    }
    WatchStep::Continue(next)
}

/// The middle of `text` when it starts with `prefix` and ends with `suffix`; None when it does not, or when the prefix and suffix overlap.
pub fn edited_region(prefix: &str, suffix: &str, text: &str) -> Option<String> {
    if !text.starts_with(prefix) || !text.ends_with(suffix) {
        return None;
    }
    let start = prefix.len();
    let end = text.len().saturating_sub(suffix.len());
    if end < start {
        // CHOICE: a prefix and suffix that overlap leave no middle, so nothing is learned.
        return None;
    }
    Some(text[start..end].to_string())
}

/// Ends the watch from the last text read: the edited text when it still fits around the split and differs from the pasted text, otherwise None.
fn finish(watch: &Watch) -> WatchStep {
    match edited_region(&watch.prefix, &watch.suffix, &watch.last_text) {
        Some(middle) if middle != watch.pasted => WatchStep::Done(Some(middle)),
        _ => WatchStep::Done(None),
    }
}
