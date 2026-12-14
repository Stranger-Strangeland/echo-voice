// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/engine/worker.rs
//! Runs the speech engine on its own thread, one piece at a time, and reports the text as it comes.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::engine::engine::{HintInput, SpeechEngine};
use crate::engine::join::{join_pieces, prompt_with_context};

/// The engine's sample rate, 16 kHz.
const RATE: f32 = 16_000.0;
/// The audio waiting, in seconds, above which the worker reports "behind".
const BEHIND_SECONDS: f32 = 20.0;
/// The least time between two "behind" reports.
const BEHIND_GAP: Duration = Duration::from_secs(1);
/// The sentence for an engine call that panicked.
const BROKEN_CALL: &str = "The speech engine could not handle this audio. Try again.";
/// The sentence for an engine that was lost with its thread.
const LOST: &str = "The speech engine stopped unexpectedly. Try again.";

/// What the worker reports back: a piece's text, the live text, the audio falling behind, or a failure.
#[derive(Debug, Clone)]
pub enum WorkerEvent {
    /// A finished piece, with its index in the recording.
    Text { index: u32, text: String },
    /// The text so far, for the pill.
    Live(String),
    /// The seconds of audio waiting, when more than 20.0.
    Behind(f32),
    /// One sentence saying what failed; the rest carries on.
    Failed(String),
}

/// A job for the engine thread, taken in the order it was sent.
enum Job {
    Piece(u32, Vec<f32>),
    Stream(Vec<f32>),
    Finish,
}

/// A sender of jobs and the thread's handle, with the count of samples still waiting.
pub struct EngineWorker {
    jobs: Sender<Job>,
    waiting: Arc<AtomicU64>,
    handle: JoinHandle<(Vec<String>, Box<dyn SpeechEngine>)>,
}

/// Starts the engine thread; a streaming engine first gets `stream_start`.
pub fn start_worker(engine: Box<dyn SpeechEngine>, hint: HintInput, events: Sender<WorkerEvent>) -> EngineWorker {
    let (jobs, inbox) = channel::<Job>();
    let waiting = Arc::new(AtomicU64::new(0));
    let thread_waiting = Arc::clone(&waiting);
    // CHOICE: thread::spawn is used as it is; it fails only when the system cannot start a thread.
    let handle = thread::spawn(move || run(engine, hint, inbox, events, thread_waiting));
    EngineWorker { jobs, waiting, handle }
}

impl EngineWorker {
    /// Queues one piece of 16 kHz mono audio with its index; it is done after the pieces before it.
    pub fn submit_piece(&self, index: u32, pcm: Vec<f32>) {
        let samples = pcm.len() as u64;
        self.send(Job::Piece(index, pcm), samples);
    }

    /// Queues a chunk of audio for the engine's stream (used by a streaming engine only).
    pub fn submit_stream(&self, pcm: Vec<f32>) {
        let samples = pcm.len() as u64;
        self.send(Job::Stream(pcm), samples);
    }

    /// Waits for every job, then returns the pieces' texts in index order (one text from the stream for a streaming engine), and gives the engine back.
    pub fn finish(self) -> (Vec<String>, Box<dyn SpeechEngine>) {
        let _ = self.jobs.send(Job::Finish);
        match self.handle.join() {
            Ok(result) => result,
            Err(_) => {
                // CHOICE: a thread that ended in a panic gives back a stand-in engine that reports it stopped.
                let stand_in: Box<dyn SpeechEngine> = Box::new(LostEngine);
                (Vec::new(), stand_in)
            }
        }
    }

    /// Counts the samples as waiting, then queues the job; a job that cannot be queued is not counted.
    fn send(&self, job: Job, samples: u64) {
        self.waiting.fetch_add(samples, Ordering::Relaxed);
        if self.jobs.send(job).is_err() {
            self.waiting.fetch_sub(samples, Ordering::Relaxed);
        }
    }
}

/// The engine thread: takes jobs in order until `Finish`, then gives back the texts and the engine.
fn run(
    mut engine: Box<dyn SpeechEngine>,
    hint: HintInput,
    inbox: Receiver<Job>,
    events: Sender<WorkerEvent>,
    waiting: Arc<AtomicU64>,
) -> (Vec<String>, Box<dyn SpeechEngine>) {
    let streaming = engine.streams();
    let mut pieces: Vec<(u32, String)> = Vec::new();
    let mut committed = String::new();
    let mut last_behind: Option<Instant> = None;
    if streaming {
        if let Err(message) = guarded(|| engine.stream_start(&hint)) {
            let _ = events.send(WorkerEvent::Failed(message));
        }
    }
    while let Ok(job) = inbox.recv() {
        match job {
            Job::Finish => break,
            Job::Piece(index, pcm) => {
                report_behind(&waiting, &events, &mut last_behind);
                let samples = pcm.len() as u64;
                let piece_hint = hint_with_context(&hint, &pieces);
                let text = match guarded(|| engine.transcribe(&pcm, &piece_hint)) {
                    Ok(text) => text,
                    Err(message) => {
                        // CHOICE: a failed piece gives empty text, so the other pieces still join.
                        let _ = events.send(WorkerEvent::Failed(message));
                        String::new()
                    }
                };
                waiting.fetch_sub(samples, Ordering::Relaxed);
                pieces.push((index, text.clone()));
                let _ = events.send(WorkerEvent::Text { index, text });
                let so_far: Vec<String> = pieces.iter().map(|(_, t)| t.clone()).collect();
                let _ = events.send(WorkerEvent::Live(join_pieces(&so_far)));
            }
            Job::Stream(pcm) => {
                report_behind(&waiting, &events, &mut last_behind);
                let samples = pcm.len() as u64;
                match guarded(|| engine.stream_feed(&pcm)) {
                    Ok(text) => {
                        committed = text.clone();
                        let _ = events.send(WorkerEvent::Live(text));
                    }
                    Err(message) => {
                        let _ = events.send(WorkerEvent::Failed(message));
                    }
                }
                waiting.fetch_sub(samples, Ordering::Relaxed);
            }
        }
    }
    let texts = if streaming {
        match guarded(|| engine.stream_finish()) {
            Ok(text) => vec![text],
            Err(message) => {
                // CHOICE: when the stream's final text fails, the committed text so far is used.
                let _ = events.send(WorkerEvent::Failed(message));
                vec![committed]
            }
        }
    } else {
        pieces.sort_by_key(|(index, _)| *index);
        pieces.into_iter().map(|(_, text)| text).collect()
    };
    (texts, engine)
}

/// The hint for the next piece: the dictionary prompt first, then the text of the pieces so far as context,
/// so the model can tell whether a pause ended a sentence. With no earlier text the hint is returned as it is.
fn hint_with_context(hint: &HintInput, pieces: &[(u32, String)]) -> HintInput {
    let earlier: Vec<String> = pieces.iter().map(|(_, text)| text.clone()).collect();
    let earlier = join_pieces(&earlier);
    if earlier.is_empty() {
        return hint.clone();
    }
    let mut with_context = hint.clone();
    with_context.prompt = prompt_with_context(hint.prompt.as_deref(), &earlier);
    with_context
}

/// Reports "behind" when the audio waiting is more than 20 seconds, at most once a second.
fn report_behind(waiting: &AtomicU64, events: &Sender<WorkerEvent>, last: &mut Option<Instant>) {
    // CHOICE: "behind" is checked each time a job arrives.
    let seconds = waiting.load(Ordering::Relaxed) as f32 / RATE;
    let due = match *last {
        Some(at) => at.elapsed() >= BEHIND_GAP,
        None => true,
    };
    if seconds > BEHIND_SECONDS && due {
        *last = Some(Instant::now());
        let _ = events.send(WorkerEvent::Behind(seconds));
    }
}

/// Runs one engine call; a panic inside the engine becomes a sentence, so the thread and its engine survive.
fn guarded<T>(call: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    // CHOICE: a panic inside an engine call is caught and reported, and the engine is kept.
    catch_unwind(AssertUnwindSafe(call)).unwrap_or_else(|_| Err(BROKEN_CALL.to_string()))
}

/// Stands in for an engine that was lost with its thread; every call reports that it stopped.
struct LostEngine;

impl SpeechEngine for LostEngine {
    fn transcribe(&mut self, _pcm: &[f32], _hint: &HintInput) -> Result<String, String> {
        Err(LOST.to_string())
    }

    fn streams(&self) -> bool {
        false
    }

    fn stream_start(&mut self, _hint: &HintInput) -> Result<(), String> {
        Err(LOST.to_string())
    }

    fn stream_feed(&mut self, _pcm: &[f32]) -> Result<String, String> {
        Err(LOST.to_string())
    }

    fn stream_finish(&mut self) -> Result<String, String> {
        Err(LOST.to_string())
    }
}
