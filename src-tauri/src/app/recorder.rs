// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/app/recorder.rs
//! Runs the microphone, pause detection and speech worker for each recording.
use crate::app::events::{emit_notice, emit_pill, set_phase};
use crate::app::finish::finish_transcript;
use crate::app::state::{in_force, lock, model_places, AppState};
use crate::app::windows::{hide_pill, show_pill};
use crate::audio::capture::start_capture;
use crate::audio::level::meter_level;
use crate::audio::resample::Resampler;
use crate::dictionary::entries::merged_entries;
use crate::engine::engine::SpeechEngine;
use crate::engine::hint::{build_hint, language_for};
use crate::engine::join::{join_pieces, live_tail};
use crate::engine::loader::{load_engine, LoadedEngine};
use crate::engine::worker::{start_worker, WorkerEvent};
use crate::hotkeys::register::set_escape;
use crate::models::catalogue::find_model;
use crate::models::install::is_installed;
use crate::types::status::{NoticeKind, Phase, PillUpdate};
use crate::util::time::now_ms;
use crate::vad::detector::FRAME_SAMPLES;
use crate::vad::pieces::PieceCutter;
use crate::vad::silero::best_detector;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Manager};
const NO_MODEL: &str = "No speech model is installed. Download or import one in Settings > Model.";
const NO_MICROPHONE: &str = "No microphone found. Choose one in Settings.";
const BEHIND: &str = "This computer is falling behind. A smaller model may help.";
/// A command sent to the thread that owns an active recording.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecorderCmd { Stop, Cancel }
/// The command channel and start time of the active recording.
pub struct RecorderHandle {
    /// Sends a stop or cancel command to the audio thread.
    pub commands: mpsc::Sender<RecorderCmd>,
    /// Milliseconds since 1970-01-01 UTC when recording started.
    pub started_ms: i64,
}
/// Loads the speech model in force when the held engine is absent or different.
pub fn ensure_engine(state: &Arc<AppState>) -> Result<(), String> {
    let model_id = in_force(state).model_id;
    let loaded = lock(&state.engine).as_ref().is_some_and(|e| e.model_id == model_id);
    if loaded { return Ok(()); }
    let info = find_model(&model_id).ok_or_else(|| NO_MODEL.to_string())?;
    let places = model_places(state);
    if !is_installed(&places, &info) { return Err(NO_MODEL.to_string()); }
    *lock(&state.engine) = Some(load_engine(&places, &info)?);
    Ok(())
}
/// Loads the speech model in force on its own thread. A model that will not load needs attention
/// and says why; one that loads clears a needs-attention left by an earlier model.
pub fn load_in_background(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let state = app.state::<Arc<AppState>>().inner().clone();
        let result = ensure_engine(&state);
        let phase = *lock(&state.phase);
        if phase != Phase::Ready && phase != Phase::NeedsAttention { return; }
        match result {
            Ok(()) => {
                if state.model_problem.swap(false, Ordering::SeqCst) && phase == Phase::NeedsAttention {
                    set_phase(&app, Phase::Ready, None);
                }
            }
            Err(message) => {
                state.model_problem.store(true, Ordering::SeqCst);
                emit_notice(&app, NoticeKind::Problem, &message, None);
                set_phase(&app, Phase::NeedsAttention, Some(message));
            }
        }
    });
}
enum LoopEnd { Stop, Cancel }
fn restore_engine(state: &Arc<AppState>, model_id: String, engine: Box<dyn SpeechEngine>) {
    *lock(&state.engine) = Some(LoadedEngine { model_id, engine });
}
fn clear_recorder(state: &Arc<AppState>) { *lock(&state.recorder) = None; }
fn microphone_failed(app: &AppHandle, state: &Arc<AppState>, loaded: LoadedEngine) {
    restore_engine(state, loaded.model_id, loaded.engine);
    clear_recorder(state);
    let _ = set_escape(app, false);
    hide_pill(app);
    set_phase(app, Phase::NeedsAttention, Some(NO_MICROPHONE.to_string()));
}
/// Starts listening, refusing a start while the previous transcript is finishing.
pub fn start_recording(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<Arc<AppState>>().inner().clone();
    // 2026-12-13 (maintainer): which key started this recording. Taken here, before any early return,
    // so a "Type it out" press that does not start a recording cannot leave the flag for the next one.
    let type_out = state.type_out_request.swap(false, std::sync::atomic::Ordering::SeqCst);
    match *lock(&state.phase) {
        Phase::Working => {
            emit_pill(app, &PillUpdate {
                live_text: String::new(), level: 0.0, seconds: 0.0,
                note: Some("Still finishing the last one.".to_string()),
            });
            return Ok(());
        }
        Phase::Listening => return Ok(()),
        _ => {}
    }
    let settings = in_force(&state);
    ensure_engine(&state).map_err(|message| {
        emit_notice(app, NoticeKind::Problem, &message, None);
        message
    })?;
    state.model_problem.store(false, Ordering::SeqCst);
    let info = find_model(&settings.model_id).ok_or_else(|| NO_MODEL.to_string())?;
    let loaded = lock(&state.engine).take().ok_or_else(|| NO_MODEL.to_string())?;
    set_phase(app, Phase::Listening, None);
    show_pill(app, settings.pill_place);
    if let Err(message) = set_escape(app, true) {
        restore_engine(&state, loaded.model_id, loaded.engine);
        set_phase(app, Phase::Ready, None);
        hide_pill(app);
        return Err(message);
    }
    let (commands, command_rx) = mpsc::channel();
    let started_ms = now_ms();
    *lock(&state.recorder) = Some(RecorderHandle { commands, started_ms });
    let thread_app = app.clone();
    std::thread::spawn(move || {
        let (audio_tx, audio_rx) = mpsc::channel();
        let capture = match start_capture(settings.microphone.as_deref(), audio_tx) {
            Ok(capture) => capture,
            Err(_) => { microphone_failed(&thread_app, &state, loaded); return; }
        };
        let LoadedEngine { model_id, engine } = loaded;
        let entries = {
            let dictionary = lock(&state.dictionary);
            let organisation = lock(&state.organisation_words);
            merged_entries(&dictionary, &organisation)
        };
        let hint = build_hint(&entries, info.hint,
            language_for(&model_id, settings.model_language.as_deref()));
        let (event_tx, event_rx) = mpsc::channel();
        let worker = start_worker(engine, hint, event_tx);
        let streaming = info.streams;
        let mut resampler = Resampler::new(capture.sample_rate());
        let mut detector = best_detector(state.resource_dir.as_deref());
        let mut cutter = PieceCutter::new();
        let mut pending = Vec::new();
        let mut recent = Vec::new();
        let mut texts: Vec<String> = Vec::new();
        let mut stream_text = String::new();
        let mut heard_speech = false;
        let mut piece_index = 0;
        let mut note = None;
        let mut last_pill = 0;
        let limit_ms = i64::from(settings.max_recording_minutes) * 60_000;
        let end = loop {
            match command_rx.try_recv() {
                Ok(RecorderCmd::Stop) => break LoopEnd::Stop,
                Ok(RecorderCmd::Cancel) => break LoopEnd::Cancel,
                Err(mpsc::TryRecvError::Disconnected) => break LoopEnd::Cancel,
                _ => {}
            }
            // CHOICE: a 100 ms receive timeout also drives pill updates and the time limit.
            let chunk = match audio_rx.recv_timeout(Duration::from_millis(100)) {
                Ok(chunk) => chunk,
                Err(RecvTimeoutError::Timeout) => Vec::new(),
                Err(RecvTimeoutError::Disconnected) => break LoopEnd::Stop,
            };
            let samples = resampler.process(&chunk);
            if streaming && !samples.is_empty() { worker.submit_stream(samples.clone()); }
            recent.extend_from_slice(&samples);
            if recent.len() > 1600 {
                let extra = recent.len() - 1600;
                recent.drain(0..extra);
            }
            pending.extend(samples);
            while pending.len() >= FRAME_SAMPLES {
                let frame: Vec<f32> = pending.drain(0..FRAME_SAMPLES).collect();
                let speech = detector.is_speech(&frame);
                heard_speech |= speech;
                if let Some(piece) = cutter.push(&frame, speech) {
                    if !streaming {
                        worker.submit_piece(piece_index, piece);
                        piece_index += 1;
                    }
                }
            }
            for event in event_rx.try_iter() {
                match event {
                    WorkerEvent::Text { index, text } => {
                        let index = index as usize;
                        if texts.len() <= index { texts.resize(index + 1, String::new()); }
                        texts[index] = text;
                    }
                    WorkerEvent::Live(text) => stream_text = text,
                    WorkerEvent::Behind(_) => note = Some(BEHIND.to_string()),
                    WorkerEvent::Failed(message) => {
                        emit_notice(&thread_app, NoticeKind::Problem, &message, None);
                    }
                }
            }
            let elapsed = now_ms() - started_ms;
            if now_ms() - last_pill >= 100 {
                let committed = if streaming { stream_text.clone() } else { join_pieces(&texts) };
                let time_note = if elapsed >= limit_ms - 60_000 {
                    Some("One minute left.".to_string())
                } else { None };
                emit_pill(&thread_app, &PillUpdate {
                    live_text: live_tail(&committed, 120), level: meter_level(&recent),
                    seconds: elapsed as f32 / 1000.0, note: note.clone().or(time_note),
                });
                last_pill = now_ms();
            }
            if elapsed >= limit_ms { break LoopEnd::Stop; }
        };
        drop(capture);
        let seconds = (now_ms() - started_ms) as f32 / 1000.0;
        match end {
            LoopEnd::Stop => {
                if !streaming {
                    if let Some(piece) = cutter.flush() { worker.submit_piece(piece_index, piece); }
                }
                set_phase(&thread_app, Phase::Working, None);
                let (texts, engine) = worker.finish();
                restore_engine(&state, model_id.clone(), engine);
                clear_recorder(&state);
                let _ = set_escape(&thread_app, false);
                if let Err(message) = finish_transcript(
                    &thread_app, texts, seconds, heard_speech, &model_id, type_out,
                ) {
                    emit_notice(&thread_app, NoticeKind::Problem, &message, None);
                    set_phase(&thread_app, Phase::NeedsAttention, Some(message));
                }
            }
            LoopEnd::Cancel => {
                let (_, engine) = worker.finish();
                restore_engine(&state, model_id, engine);
                clear_recorder(&state);
                let _ = set_escape(&thread_app, false);
                set_phase(&thread_app, Phase::Ready, None);
                hide_pill(&thread_app);
            }
        }
    });
    Ok(())
}
/// Asks the active recording to stop and finish its transcript.
pub fn stop_recording(app: &AppHandle) {
    let state = app.state::<Arc<AppState>>();
    if let Some(handle) = lock(&state.recorder).as_ref() {
        let _ = handle.commands.send(RecorderCmd::Stop);
    };
}
/// Asks the active recording to discard all of its audio and text.
pub fn cancel_recording(app: &AppHandle) {
    let state = app.state::<Arc<AppState>>();
    if let Some(handle) = lock(&state.recorder).as_ref() {
        let _ = handle.commands.send(RecorderCmd::Cancel);
    };
}
/// Starts from Ready or NeedsAttention, stops from Listening, and does nothing while Working.
pub fn toggle(app: &AppHandle) {
    let state = app.state::<Arc<AppState>>();
    let phase = *lock(&state.phase);
    match phase {
        // A start from NeedsAttention tries again, and says why if it still cannot.
        Phase::Ready | Phase::NeedsAttention => { let _ = start_recording(app); }
        Phase::Listening => stop_recording(app),
        _ => {}
    }
}
/// Reports whether the app is currently listening.
pub fn is_listening(app: &AppHandle) -> bool {
    let state = app.state::<Arc<AppState>>();
    let phase = *lock(&state.phase);
    phase == Phase::Listening
}
