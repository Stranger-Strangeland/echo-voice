// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/models/download.rs
//! Downloads model files from allowed hosts, with pause, resume, progress and checksum verification.

use crate::models::hosts::{host_of, url_allowed};
use crate::models::install::{model_file_path, ModelPlaces};
use crate::models::netlog::record_download;
use crate::models::verify::verify_file;
use crate::types::models::{DownloadProgress, DownloadState, ModelFile, ModelInfo};
use crate::types::status::NetworkUse;
use crate::util::time::{iso_utc, now_ms};
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::Duration;

const CHECKSUM_FAILED: &str = "The download did not match its checksum and was deleted. Try again.";

fn progress(info: &ModelInfo, done: u64, state: DownloadState, message: String) -> DownloadProgress {
    DownloadProgress {
        model_id: info.id.clone(),
        done_bytes: done,
        total_bytes: info.download_bytes,
        state,
        message,
    }
}

fn failed(info: &ModelInfo, send: &dyn Fn(DownloadProgress), message: String) -> Result<(), String> {
    send(progress(info, 0, DownloadState::Failed, message.clone()));
    Err(message)
}

fn write_error() -> &'static str {
    "The model file could not be written. Check the data folder and try again."
}

fn request_error(error: ureq::Error) -> String {
    match error {
        ureq::Error::StatusCode(code) => {
            format!("The download failed with HTTP status {code}. Try again.")
        }
        _ => no_network_message().to_string(),
    }
}

fn download_file(
    places: &ModelPlaces,
    info: &ModelInfo,
    file: &ModelFile,
    network_file: &Path,
    pause: &std::sync::atomic::AtomicBool,
    send: &dyn Fn(DownloadProgress),
    already_done: u64,
) -> Result<bool, String> {
    let folder = places.data_models.join(&info.id);
    fs::create_dir_all(&folder).map_err(|_| write_error().to_string())?;
    let target = folder.join(&file.name);
    let part = folder.join(format!("{}.part", file.name));
    let host = host_of(&file.url).ok_or_else(|| "This model's download address is not allowed.".to_string())?;
    record_download(
        network_file,
        &NetworkUse { utc: iso_utc(now_ms()), host, model_id: info.id.clone() },
    )?;

    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(None)
        .timeout_recv_body(Some(Duration::from_secs(30))) // Checked against ureq 3.6.0 source.
        .build()
        .into();
    let start = fs::metadata(&part).map(|meta| meta.len()).unwrap_or(0);
    let request = agent.get(&file.url);
    let request = if start > 0 {
        request.header("Range", format!("bytes={start}-"))
    } else {
        request
    };
    use ureq::ResponseExt as _;
    let response = request.call().map_err(request_error)?;
    let final_url = response.get_uri().to_string(); // Checked against ureq 3.6.0: ResponseExt::get_uri gives the final address.
    if !url_allowed(&final_url) {
        return Err("This model's download address is not allowed.".to_string());
    }
    let status = response.status().as_u16();
    let append = status == 206 && start > 0;
    if status != 200 && status != 206 {
        return Err(format!("The download failed with HTTP status {status}. Try again."));
    }
    let mut output = OpenOptions::new()
        .create(true)
        .write(true)
        .append(append)
        .truncate(!append)
        .open(&part)
        .map_err(|_| write_error().to_string())?;
    let mut reader = response.into_body().into_reader(); // Checked against ureq 3.6.0 source.
    let mut done = if append { start } else { 0 };
    let mut last_sent = 0;
    send(progress(info, already_done + done, DownloadState::Running, String::new()));
    // CHOICE: a 64 KiB read buffer keeps memory use small and pause checks responsive.
    let mut buffer = [0_u8; 65_536];
    loop {
        if pause.load(Ordering::Relaxed) {
            send(progress(info, already_done + done, DownloadState::Paused, String::new()));
            return Ok(false);
        }
        let count = reader.read(&mut buffer).map_err(|_| no_network_message().to_string())?;
        if count == 0 {
            break;
        }
        output.write_all(&buffer[..count]).map_err(|_| write_error().to_string())?;
        done += count as u64;
        if done.saturating_sub(last_sent) >= 1_000_000 {
            send(progress(info, already_done + done, DownloadState::Running, String::new()));
            last_sent = done;
        }
    }
    output.flush().map_err(|_| write_error().to_string())?;
    drop(output);
    send(progress(info, already_done + done, DownloadState::Verifying, String::new()));
    if let Err(message) = verify_file(&part, &file.sha256) {
        if message == CHECKSUM_FAILED {
            fs::remove_file(&part).map_err(|_| {
                "The download did not match its checksum. Delete the partial file and try again.".to_string()
            })?;
            return Err(CHECKSUM_FAILED.to_string());
        }
        return Err(message);
    }
    fs::rename(&part, &target).map_err(|_| write_error().to_string())?;
    Ok(true)
}

/// Downloads every missing file of a model, reporting progress and leaving partial files for resume.
pub fn download_model(
    places: &ModelPlaces,
    info: &ModelInfo,
    network_file: &Path,
    pause: &std::sync::atomic::AtomicBool,
    progress: &dyn Fn(DownloadProgress),
) -> Result<(), String> {
    for file in &info.files {
        if file.sha256 == "CHECK" {
            return failed(info, progress, "This model's download is not ready yet.".to_string());
        }
        if !url_allowed(&file.url) {
            return failed(info, progress, "This model's download address is not allowed.".to_string());
        }
    }
    let mut already_done = 0;
    for file in &info.files {
        if model_file_path(places, info, file).is_some() {
            already_done += file.bytes;
            continue;
        }
        match download_file(places, info, file, network_file, pause, progress, already_done) {
            Ok(true) => already_done += file.bytes,
            Ok(false) => return Ok(()),
            Err(message) => return failed(info, progress, message),
        }
    }
    progress(DownloadProgress {
        model_id: info.id.clone(),
        done_bytes: info.download_bytes,
        total_bytes: info.download_bytes,
        state: DownloadState::Done,
        message: String::new(),
    });
    Ok(())
}

/// Returns the sentence shown when a model download cannot reach the network.
pub fn no_network_message() -> &'static str {
    "No network. Try again when this computer is online."
}
