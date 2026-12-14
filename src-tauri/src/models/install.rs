// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/models/install.rs
//! Finds, imports and deletes the model files held by Echo Voice.

use crate::models::catalogue::catalogue;
use crate::models::verify::verify_file;
use crate::types::models::{ModelFile, ModelInfo};
use std::fs;
use std::path::{Path, PathBuf};

/// The folders searched for model files, in the order used by the install rules.
#[derive(Debug, Clone)]
pub struct ModelPlaces {
    /// The application's data-folder model directory.
    pub data_models: PathBuf,
    /// The organisation's model directory, when one is configured.
    pub org_folder: Option<PathBuf>,
    /// The application's resource folder, when one is available.
    pub resources: Option<PathBuf>,
}

/// Finds one model file, checking the organisation, resources and data folder in that order.
pub fn model_file_path(
    places: &ModelPlaces,
    info: &ModelInfo,
    file: &ModelFile,
) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(folder) = &places.org_folder {
        candidates.push(folder.join(&info.id).join(&file.name));
        candidates.push(folder.join(&file.name));
    }
    if let Some(resources) = &places.resources {
        candidates.push(resources.join("models").join(&info.id).join(&file.name));
    }
    candidates.push(places.data_models.join(&info.id).join(&file.name));
    candidates.into_iter().find(|path| path.is_file())
}

/// Returns whether every file belonging to a model can be found.
pub fn is_installed(places: &ModelPlaces, info: &ModelInfo) -> bool {
    info.files
        .iter()
        .all(|file| model_file_path(places, info, file).is_some())
}

/// Lists the installed models in catalogue order.
pub fn installed_ids(places: &ModelPlaces) -> Vec<String> {
    catalogue()
        .iter()
        .filter(|info| is_installed(places, info))
        .map(|info| info.id.clone())
        .collect()
}

/// Finds the model's first file, which is the file its engine loads.
pub fn first_file_path(places: &ModelPlaces, info: &ModelInfo) -> Option<PathBuf> {
    info.files
        .first()
        .and_then(|file| model_file_path(places, info, file))
}

/// Verifies and copies a chosen model file into the data folder.
pub fn import_model(places: &ModelPlaces, info: &ModelInfo, from: &Path) -> Result<(), String> {
    let source_name = from.file_name();
    let file = info.files.iter().find(|file| {
        source_name.is_some_and(|name| name == std::ffi::OsStr::new(&file.name))
    });
    let Some(file) = file else {
        return Err(format!("This file is not part of {}.", info.name));
    };
    verify_file(from, &file.sha256)?;

    let folder = places.data_models.join(&info.id);
    fs::create_dir_all(&folder).map_err(|error| {
        format!("The model folder could not be made: {error}. Try importing again.")
    })?;
    let destination = folder.join(&file.name);
    let partial = folder.join(format!("{}.part", file.name));
    if let Err(error) = fs::copy(from, &partial) {
        let _ = fs::remove_file(&partial);
        return Err(format!(
            "The model file could not be copied: {error}. Try importing again."
        ));
    }
    fs::rename(&partial, &destination).map_err(|error| {
        format!(
            "The model file could not be moved into place: {error}. Try importing again."
        )
    })
}

/// Deletes a model's data-folder copy after applying the deletion refusals.
pub fn delete_model(places: &ModelPlaces, info: &ModelInfo, in_use: &str) -> Result<(), String> {
    if info.id == in_use {
        return Err("Choose another model before deleting this one.".to_string());
    }
    if info.bundled {
        return Err("Whisper Large comes with Echo Voice and cannot be deleted.".to_string());
    }
    if let Some(org_folder) = &places.org_folder {
        let organisation_file = info.files.iter().any(|file| {
            model_file_path(places, info, file)
                .is_some_and(|path| path.starts_with(org_folder))
        });
        if organisation_file {
            return Err("This model was installed by your organisation.".to_string());
        }
    }

    let folder = places.data_models.join(&info.id);
    match fs::remove_dir_all(&folder) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!(
            "The model could not be deleted: {error}. Try again."
        )),
    }
}
