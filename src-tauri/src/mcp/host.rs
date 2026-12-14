// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/mcp/host.rs
//! The ToolHost that answers MCP tool calls from the app's shared state.

use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::app::state::{in_force, lock, status_of, AppState};
use crate::dictionary::entries::{add_word as add_dict_word, merged_entries};
use crate::dictionary::store::save_dictionary;
use crate::mcp::calls::push_call;
use crate::mcp::protocol::ToolHost;
use crate::store::files::read_transcript;
use crate::tidy::ops;
use crate::types::dictionary::{DictEntry, EntrySource};
use crate::types::mcp::McpCall;
use crate::types::status::Status;
use crate::types::tidy::{TidyResult, TidyRule, TidySource};
use crate::types::transcript::{Transcript, TranscriptMeta};
use crate::util::time::{iso_utc, now_ms};

/// The sentence for a tidy rule change while the switch is off.
pub const TIDY_EDIT_OFF: &str = "Changing tidy rules over MCP is turned off in Echo Voice's Settings.";

/// The app's answer to MCP: every tool reads the shared state through this.
pub struct AppToolHost {
    /// The app's shared state.
    pub state: Arc<AppState>,
}

impl ToolHost for AppToolHost {
    fn status(&self) -> Status {
        status_of(&self.state)
    }

    fn latest(&self) -> Option<Transcript> {
        lock(&self.state.latest).clone()
    }

    fn list(&self, limit: u32, since_ms: Option<i64>) -> Vec<TranscriptMeta> {
        let metas = lock(&self.state.index).clone();
        let mut kept: Vec<TranscriptMeta> = metas
            .into_iter()
            .filter(|meta| match since_ms {
                Some(since) => meta.created_ms >= since,
                None => true,
            })
            .collect();
        kept.sort_by(|a, b| b.created_ms.cmp(&a.created_ms).then(a.id.cmp(&b.id)));
        kept.truncate(limit as usize);
        kept
    }

    fn get(&self, id: &str) -> Option<Transcript> {
        let meta = lock(&self.state.index).iter().find(|m| m.id == id)?.clone();
        read_transcript(&self.state.paths.transcripts, &meta).ok()
    }

    fn wait_next(&self, timeout_seconds: u32) -> Option<Transcript> {
        // Waits on `done_count` with `done_signal` (app/state.rs), until it rises or the time is up.
        let deadline = Instant::now() + Duration::from_secs(timeout_seconds as u64);
        let mut guard = lock(&self.state.done_count);
        let start = *guard;
        while *guard == start {
            let now = Instant::now();
            if now >= deadline {
                return None;
            }
            guard = match self.state.done_signal.wait_timeout(guard, deadline - now) {
                Ok((g, _timed_out)) => g,
                Err(poisoned) => poisoned.into_inner().0,
            };
        }
        drop(guard);
        self.latest()
    }

    fn dictionary(&self) -> Vec<DictEntry> {
        let file = lock(&self.state.dictionary).clone();
        let organisation = lock(&self.state.organisation_words).clone();
        merged_entries(&file, &organisation)
    }

    fn dictionary_add_allowed(&self) -> bool {
        in_force(&self.state).mcp_dictionary_add
    }

    fn add_word(&self, word: &str, heard: Option<&str>) -> Result<DictEntry, String> {
        if !self.dictionary_add_allowed() {
            return Err(
                "Adding dictionary words over MCP is turned off in Echo Voice's Settings."
                    .to_string(),
            );
        }
        let now = now_ms();
        let mut file = lock(&self.state.dictionary).clone();
        let (new_file, entry) =
            add_dict_word(&file, word, heard, EntrySource::You, &iso_utc(now))?;
        file = new_file;
        save_dictionary(&self.state.paths.dictionary_file, &file)?;
        *lock(&self.state.dictionary) = file;
        Ok(entry)
    }

    fn tidy_edit_allowed(&self) -> bool {
        in_force(&self.state).mcp_tidy_edit
    }

    fn tidy_rules(&self) -> Vec<TidyRule> {
        ops::list_rules(&self.state)
    }

    fn tidy_rule(&self, id: &str) -> Option<TidyRule> {
        ops::get_rule(&self.state, id)
    }

    fn tidy_preview(&self, text: &str) -> TidyResult {
        ops::preview(&self.state, text)
    }

    fn tidy_save(&self, rule: TidyRule) -> Result<(Vec<TidyRule>, TidyRule), String> {
        // The same switch that lists the write tools guards the write itself, so a switch turned off
        // after a client listed the tools still stops the call.
        if !self.tidy_edit_allowed() {
            return Err(TIDY_EDIT_OFF.to_string());
        }
        ops::save_rule(&self.state, rule, TidySource::Mcp)
    }

    fn tidy_delete(&self, id: &str) -> Result<Vec<TidyRule>, String> {
        if !self.tidy_edit_allowed() {
            return Err(TIDY_EDIT_OFF.to_string());
        }
        ops::delete_rule_by_id(&self.state, id)
    }

    fn tidy_move(&self, id: &str, to_index: usize) -> Result<Vec<TidyRule>, String> {
        if !self.tidy_edit_allowed() {
            return Err(TIDY_EDIT_OFF.to_string());
        }
        ops::move_rule_to(&self.state, id, to_index)
    }

    fn record_call(&self, client: &str, tool: &str) {
        let call = McpCall {
            utc: iso_utc(now_ms()),
            client: client.to_string(),
            tool: tool.to_string(),
        };
        let calls = lock(&self.state.mcp_calls).clone();
        let calls = push_call(&calls, call);
        *lock(&self.state.mcp_calls) = calls;
    }

    fn version(&self) -> String {
        env!("CARGO_PKG_VERSION").to_string()
    }
}
