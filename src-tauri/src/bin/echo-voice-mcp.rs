// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/bin/echo-voice-mcp.rs
//! The MCP bridge program: it relays one MCP client's lines between standard input and output and the running app's local socket.

use echo_voice_lib::mcp::rpc::{error_response, parse_text, to_request};
use echo_voice_lib::mcp::socket::{connect_bridge, socket_name};
use echo_voice_lib::util::atomic::read_text;
use echo_voice_lib::util::paths::{data_paths, DataPaths};
use interprocess::local_socket::Stream;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;

/// The -32000 code for a request the app cannot answer.
const OFFLINE_CODE: i64 = -32000;

/// The sentence sent to the MCP client when the app cannot be reached.
const OFFLINE_MESSAGE: &str = "Echo Voice is not running, or MCP is off in its Settings.";

/// Connects to the app, then relays lines until standard input closes; without a connection, answers requests as offline.
fn main() {
    match connect() {
        Ok(stream) => bridge(stream),
        Err(message) => {
            eprintln!("{message}");
            answer_offline();
        }
    }
}

/// Finds the data folder, reads the token the app wrote, and connects to the app's socket.
fn connect() -> Result<Stream, String> {
    let paths = data_paths()?;
    let token = read_token(&paths)?;
    connect_bridge(&socket_name(&paths), &token)
}

/// Reads the token file; the bridge never makes a token, only the app does.
fn read_token(paths: &DataPaths) -> Result<String, String> {
    // CHOICE: the wording of the missing-token message is the bridge's own.
    match read_text(&paths.token_file)? {
        Some(text) if !text.trim().is_empty() => Ok(text.trim().to_string()),
        _ => Err("The MCP token file is missing. Turn MCP on in Echo Voice's Settings, then try again.".to_string()),
    }
}

/// Copies standard input to the socket and the socket's lines to standard output, on two threads.
fn bridge(stream: Stream) {
    // `&Stream` implements Read and Write (interprocess 2.4.11 stream/enum.rs), so one shared stream serves both threads; `split` is deprecated there.
    let stream = Arc::new(stream);
    let reader = Arc::clone(&stream);
    let (done_tx, done_rx) = mpsc::channel::<()>();
    thread::spawn(move || {
        copy_socket_to_stdout(&*reader);
        let _ = done_tx.send(());
    });
    let mut send = &*stream;
    for line in io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if write_line(&mut send, &line).is_err() {
            eprintln!("Lost the connection to Echo Voice. Start the MCP client again.");
            break;
        }
    }
    // CHOICE: standard input has closed; a socket half cannot be shut down in this crate, so the last replies get a few seconds to arrive and then the program ends.
    let _ = done_rx.recv_timeout(Duration::from_secs(3));
}

/// Copies each line from the socket to standard output, flushing after each line.
fn copy_socket_to_stdout<R: Read>(recv: R) {
    let stdout = io::stdout();
    for line in BufReader::new(recv).lines() {
        let Ok(line) = line else { break };
        let mut out = stdout.lock();
        if write_line(&mut out, &line).is_err() {
            break;
        }
    }
}

/// Answers each request that has an id with the offline error, and says nothing else.
fn answer_offline() {
    // CHOICE: a line that is not a request (bad JSON, a batch, a notification) gets no answer.
    let stdout = io::stdout();
    for line in io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let Ok(request) = parse_text(&line).and_then(|message| to_request(&message)) else {
            continue;
        };
        let Some(id) = request.id else { continue };
        let reply = error_response(&id, OFFLINE_CODE, OFFLINE_MESSAGE);
        let mut out = stdout.lock();
        if write_line(&mut out, &reply.to_string()).is_err() {
            break;
        }
    }
}

/// Writes one line and a newline, then flushes, so the other side gets it at once.
fn write_line<W: Write + ?Sized>(out: &mut W, line: &str) -> io::Result<()> {
    out.write_all(line.as_bytes())?;
    out.write_all(b"\n")?;
    out.flush()
}
