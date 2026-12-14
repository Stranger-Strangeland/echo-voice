// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/models_verify.rs
// Tests the model checksum verification and model install helpers.

use echo_voice_lib::models::catalogue::{catalogue, find_model};
use echo_voice_lib::models::install::{
    first_file_path, installed_ids, is_installed, ModelPlaces, delete_model,
};
use echo_voice_lib::models::verify::{sha256_hex, sha256_file, verify_file};

const EXPECTED_ABC: &str =
    "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

// CHOICE: a small helper makes a uniquely named temp folder under the system temp dir.
fn temp_dir(name: &str) -> std::path::PathBuf {
    let base = std::env::temp_dir();
    let dir = base.join(format!("{}_{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("make test temp folder");
    dir
}

#[test]
fn sha256_hex_of_abc_is_the_known_sum() {
    assert_eq!(sha256_hex(b"abc"), EXPECTED_ABC);
}

#[test]
fn sha256_file_of_abc_matches() {
    let dir = temp_dir("sha256_file_of_abc_matches");
    let path = dir.join("abc.txt");
    std::fs::write(&path, b"abc").expect("write abc file");
    assert_eq!(sha256_file(&path).expect("sha256_file of abc"), EXPECTED_ABC);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn verify_file_with_check_is_err() {
    let dir = temp_dir("verify_file_with_check_is_err");
    let path = dir.join("model.bin");
    std::fs::write(&path, b"abc").expect("write model file");
    let err = verify_file(&path, "CHECK").unwrap_err();
    assert_eq!(
        err,
        "This model's checksum is not known yet, so it cannot be checked."
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn verify_file_wrong_sum_err_right_sum_ok() {
    let dir = temp_dir("verify_file_wrong_sum_err_right_sum_ok");
    let path = dir.join("model.bin");
    std::fs::write(&path, b"abc").expect("write model file");
    let right = sha256_hex(b"abc");
    assert!(verify_file(&path, "0000").is_err());
    assert!(verify_file(&path, &right).is_ok());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn empty_temp_folder_no_models_installed() {
    let dir = temp_dir("empty_temp_folder_no_models_installed");
    let places = ModelPlaces {
        data_models: dir.join("models"),
        org_folder: None,
        resources: None,
    };
    for info in catalogue() {
        assert!(
            !is_installed(&places, &info),
            "{} should not be installed",
            info.id
        );
    }
    assert!(installed_ids(&places).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn placed_file_makes_model_installed() {
    let dir = temp_dir("placed_file_makes_model_installed");
    let data_models = dir.join("models");
    let places = ModelPlaces {
        data_models: data_models.clone(),
        org_folder: None,
        resources: None,
    };
    let info = find_model("whisper-large-v3-turbo").expect("whisper model in catalogue");
    let file = info.files.first().expect("model has a file").clone();
    let model_dir = data_models.join(&info.id);
    std::fs::create_dir_all(&model_dir).expect("make model folder");
    let file_path = model_dir.join(&file.name);
    std::fs::write(&file_path, b"model bytes").expect("write model file");
    assert!(is_installed(&places, &info), "{} should be installed", info.id);
    assert_eq!(first_file_path(&places, &info), Some(file_path));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn delete_model_in_use_and_another_ok() {
    // CHOICE: two non-bundled models are used so the in-use refusal is the only refusal.
    let dir = temp_dir("delete_model_in_use_and_another_ok");
    let data_models = dir.join("models");
    let places = ModelPlaces {
        data_models: data_models.clone(),
        org_folder: None,
        resources: None,
    };
    let in_use = find_model("kb-whisper-large").expect("kb model in catalogue");
    let other = find_model("nordlyd-asr-qwen-1.7b").expect("nordlyd model in catalogue");
    for info in [&in_use, &other] {
        let model_dir = data_models.join(&info.id);
        std::fs::create_dir_all(&model_dir).expect("make model folder");
        let file = info.files.first().expect("model has a file").clone();
        std::fs::write(model_dir.join(&file.name), b"model bytes").expect("write model file");
    }
    assert!(delete_model(&places, &in_use, &in_use.id).is_err());
    assert!(delete_model(&places, &other, &in_use.id).is_ok());
    let other_dir = data_models.join(&other.id);
    assert!(!other_dir.exists(), "deleted model folder should be gone");
    let _ = std::fs::remove_dir_all(&dir);
}
