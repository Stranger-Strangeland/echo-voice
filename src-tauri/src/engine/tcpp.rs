// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/engine/tcpp.rs
//! Adapts a transcribe.cpp model and session to the speech engine interface.

// 2026-12-12, checked against transcribe-cpp 0.6.0's own source: `Session::stream`
// gives a `Stream<'_>` that borrows the session, so an open stream cannot sit in this struct beside
// it. While a stream is open, the session moves to a thread of its own that holds the stream and is
// fed through a channel; the thread hands the session back when the stream ends.

use std::path::Path;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread::JoinHandle;

use transcribe_cpp::{Feature, Model, RunOptions, Session, StreamOptions};

use crate::engine::engine::{HintInput, SpeechEngine};

/// One request to the thread that holds an open stream; each carries the channel for its answer.
enum StreamCall {
    Feed(Vec<f32>, Sender<Result<String, String>>),
    Finish(Sender<Result<String, String>>),
}

/// The thread holding an open stream, and the way to reach it.
struct OpenStream {
    calls: Sender<StreamCall>,
    thread: JoinHandle<Session>,
}

/// A loaded transcribe.cpp model, its session, and any open streaming session.
pub struct TcppEngine {
    model: Model,
    /// The session, except while a stream holds it on its own thread.
    session: Option<Session>,
    streams: bool,
    stream: Option<OpenStream>,
}

/// Loads a transcribe.cpp model and creates its transcription session.
pub fn load_tcpp(path: &Path, streams: bool) -> Result<TcppEngine, String> {
    let model = Model::load(path).map_err(|error| {
        format!("The speech model could not be loaded: {error}. Choose another model in Settings > Model.")
    })?;
    let session = model.session().map_err(|error| {
        format!("The speech model could not start a session: {error}. Choose another model in Settings > Model.")
    })?;
    Ok(TcppEngine { model, session: Some(session), streams, stream: None })
}

fn run_options(model: &Model, hint: &HintInput) -> RunOptions {
    let mut options = RunOptions::default();
    if model.supports(Feature::ContextPrompt) {
        options.prompt = hint.prompt.clone();
    }
    if model.supports(Feature::Vocabulary) {
        options.vocabulary = hint.vocabulary.clone();
    }
    // transcribe.cpp checks the code against the model's own language list and refuses one it lacks.
    options.language = hint.language.clone();
    options
}

fn run_error(error: transcribe_cpp::Error) -> String {
    format!("The speech model could not transcribe the audio: {error}. Try again.")
}

const NO_STREAM: &str = "No transcription stream is open.";

/// Opens the stream on its own thread and answers calls until Finish or until the engine goes away.
fn stream_thread(
    mut session: Session,
    options: RunOptions,
    ready: Sender<Result<(), String>>,
    calls: Receiver<StreamCall>,
) -> Session {
    let failure = match session.stream(&options, &StreamOptions::default()) {
        Err(error) => Some(run_error(error)),
        Ok(mut stream) => {
            let _ = ready.send(Ok(()));
            while let Ok(call) = calls.recv() {
            match call {
                StreamCall::Feed(pcm, reply) => {
                    let answer = stream.feed(&pcm).map(|_| stream.text().committed).map_err(run_error);
                    let _ = reply.send(answer);
                }
                StreamCall::Finish(reply) => {
                    let answer = stream.finalize().map(|_| stream.text().full.trim().to_string()).map_err(run_error);
                    let _ = reply.send(answer);
                    break;
                }
            }
            }
            None
        }
    };
    if let Some(message) = failure {
        let _ = ready.send(Err(message));
    }
    session
}

impl TcppEngine {
    fn ask(&self, call: impl FnOnce(Sender<Result<String, String>>) -> StreamCall) -> Result<String, String> {
        let open = self.stream.as_ref().ok_or_else(|| NO_STREAM.to_string())?;
        let (reply, answer) = channel();
        open.calls.send(call(reply)).map_err(|_| NO_STREAM.to_string())?;
        answer.recv().map_err(|_| NO_STREAM.to_string())?
    }

    /// Takes the session back from a stream thread that has ended.
    fn close_stream(&mut self) {
        if let Some(open) = self.stream.take() {
            drop(open.calls);
            if let Ok(session) = open.thread.join() {
                self.session = Some(session);
            }
        }
    }
}

impl SpeechEngine for TcppEngine {
    fn transcribe(&mut self, pcm: &[f32], hint: &HintInput) -> Result<String, String> {
        self.close_stream();
        let options = run_options(&self.model, hint);
        let session = self.session.as_mut().ok_or_else(|| "The speech model has no session.".to_string())?;
        match session.run(pcm, &options) {
            Ok(result) => Ok(result.text.trim().to_string()),
            Err(transcribe_cpp::Error::InputTooShort(_)) => Ok(String::new()),
            Err(error) => Err(run_error(error)),
        }
    }

    fn streams(&self) -> bool {
        self.streams
    }

    fn stream_start(&mut self, hint: &HintInput) -> Result<(), String> {
        if !self.streams {
            return Err("This speech model does not stream.".to_string());
        }
        self.close_stream();
        let session = self.session.take().ok_or_else(|| "The speech model has no session.".to_string())?;
        let options = run_options(&self.model, hint);
        let (calls, inbox) = channel();
        let (ready, started) = channel();
        let thread = std::thread::Builder::new()
            .name("ev-stream".to_string())
            .spawn(move || stream_thread(session, options, ready, inbox))
            .map_err(|error| format!("The transcription stream could not start: {error}."))?;
        self.stream = Some(OpenStream { calls, thread });
        match started.recv() {
            Ok(Ok(())) => Ok(()),
            Ok(Err(message)) => {
                self.close_stream();
                Err(message)
            }
            Err(_) => {
                self.close_stream();
                Err("The transcription stream could not start.".to_string())
            }
        }
    }

    fn stream_feed(&mut self, pcm: &[f32]) -> Result<String, String> {
        let chunk = pcm.to_vec();
        self.ask(move |reply| StreamCall::Feed(chunk, reply))
    }

    fn stream_finish(&mut self) -> Result<String, String> {
        let answer = self.ask(StreamCall::Finish);
        self.close_stream();
        answer
    }
}
