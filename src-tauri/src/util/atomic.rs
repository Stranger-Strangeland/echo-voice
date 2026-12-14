// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/util/atomic.rs
//! Safe file helpers: whole-file writes by temporary file and rename, plain reads, line appends and removals.

use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

/// The temporary file's path: the file's own name with ".tmp" added, in the same folder.
fn temp_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    name.push(".tmp");
    path.with_file_name(name)
}

/// Opens a file for writing, owner-only (0600) on Unix.
fn open_private(path: &Path, append: bool) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.create(true).write(true);
    if append {
        options.append(true);
    } else {
        options.truncate(true);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

/// Sets the file to owner-only (0600) on Unix; does nothing elsewhere.
fn make_private(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // CHOICE: a failure here is ignored, as the file was already created with 0600.
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
}

/// Writes `bytes` to a temporary file beside `path`, flushes it, makes it private on Unix, then renames it over `path`.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let temp = temp_path(path);
    let written = (|| -> std::io::Result<()> {
        let mut file = open_private(&temp, false)?;
        file.write_all(bytes)?;
        file.flush()?;
        file.sync_all()?;
        Ok(())
    })();
    if let Err(e) = written {
        let _ = fs::remove_file(&temp);
        return Err(format!(
            "Could not save a file in {} ({}). Check that the folder exists and has free space, then try again.",
            folder_name(path),
            e
        ));
    }
    make_private(&temp);
    if let Err(e) = fs::rename(&temp, path) {
        let _ = fs::remove_file(&temp);
        return Err(format!(
            "Could not finish saving a file in {} ({}). Close any program using it, then try again.",
            folder_name(path),
            e
        ));
    }
    Ok(())
}

/// Reads a whole text file; returns None when the file does not exist.
pub fn read_text(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!(
            "Could not read a file in {} ({}). Check that it is a text file you can open, then try again.",
            folder_name(path),
            e
        )),
    }
}

/// Appends `line` and a line break to the file, creating it (0600 on Unix) when it is not there.
pub fn append_line(path: &Path, line: &str) -> Result<(), String> {
    let mut text = String::with_capacity(line.len() + 1);
    text.push_str(line);
    text.push('\n');
    let result = (|| -> std::io::Result<()> {
        let mut file = open_private(path, true)?;
        // CHOICE: one write call for the line and its break, so a line is not split in two.
        file.write_all(text.as_bytes())?;
        file.flush()?;
        Ok(())
    })();
    match result {
        Ok(()) => {
            make_private(path);
            Ok(())
        }
        Err(e) => Err(format!(
            "Could not add to a file in {} ({}). Check that the folder exists and has free space, then try again.",
            folder_name(path),
            e
        )),
    }
}

/// Deletes the file; does nothing when it is not there.
pub fn remove_if_present(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!(
            "Could not delete a file in {} ({}). Close any program using it, then try again.",
            folder_name(path),
            e
        )),
    }
}

/// The name of the file's folder, for messages (no full paths are written into code, but a name helps the person).
fn folder_name(path: &Path) -> String {
    path.parent()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "its folder".to_string())
}
