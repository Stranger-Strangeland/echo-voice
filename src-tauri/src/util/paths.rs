// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/util/paths.rs
//! Works out where Echo Voice keeps its files in the system's app-data folder and makes the folders.

use std::path::PathBuf;

/// Every file and folder Echo Voice keeps, under one data folder.
#[derive(Debug, Clone)]
pub struct DataPaths {
    pub root: PathBuf,
    pub transcripts: PathBuf,
    pub models: PathBuf,
    pub settings_file: PathBuf,
    pub dictionary_file: PathBuf,
    pub pairs_file: PathBuf,
    /// The tidy rules, in the order they apply.
    pub tidy_rules_file: PathBuf,
    pub index_file: PathBuf,
    pub network_file: PathBuf,
    pub token_file: PathBuf,
    pub socket_file: PathBuf,
}

/// The data folder's name: "echo-voice" on Linux, "Echo Voice" elsewhere.
pub fn app_folder_name() -> &'static str {
    if cfg!(target_os = "linux") {
        "echo-voice"
    } else {
        "Echo Voice"
    }
}

/// Builds every path under `root`, without touching the disk.
pub fn paths_in(root: PathBuf) -> DataPaths {
    let transcripts = root.join("transcripts");
    DataPaths {
        models: root.join("models"),
        settings_file: root.join("settings.json"),
        dictionary_file: root.join("dictionary.json"),
        pairs_file: root.join("pairs.json"),
        tidy_rules_file: root.join("tidy-rules.json"),
        index_file: transcripts.join("index.jsonl"),
        network_file: root.join("network.jsonl"),
        token_file: root.join("mcp.token"),
        socket_file: root.join("mcp.sock"),
        transcripts,
        root,
    }
}

/// The paths under the system's app-data folder joined with `app_folder_name()`.
pub fn data_paths() -> Result<DataPaths, String> {
    match dirs::data_dir() {
        Some(base) => Ok(paths_in(base.join(app_folder_name()))),
        None => Err(
            "Echo Voice could not find your app-data folder. Check that your user account has a home folder, then try again."
                .to_string(),
        ),
    }
}

/// Makes the root, transcripts and models folders; on Unix the root is set to 0700.
pub fn ensure_dirs(paths: &DataPaths) -> Result<(), String> {
    for dir in [&paths.root, &paths.transcripts, &paths.models] {
        std::fs::create_dir_all(dir).map_err(|e| {
            format!(
                "Echo Voice could not make the folder {} ({}). Check the folder's permissions, then try again.",
                dir.display(),
                e
            )
        })?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // CHOICE: only the root is restricted; the folders inside it are reached through it.
        std::fs::set_permissions(&paths.root, std::fs::Permissions::from_mode(0o700)).map_err(|e| {
            format!(
                "Echo Voice could not make its data folder private ({}). Check the folder's permissions, then try again.",
                e
            )
        })?;
    }
    Ok(())
}
