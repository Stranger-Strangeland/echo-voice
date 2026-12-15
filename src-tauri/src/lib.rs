// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/lib.rs
//! The crate root of echo_voice_lib: it declares the modules and starts the Tauri app.
// NOTE: the leaf `pub mod` lines below have no `///` comment, to keep this file short.
// The module map, written inline so that no mod.rs file is needed.
/// The shared data types, as they cross into the window.
pub mod types {
    pub mod transcript;
    pub mod settings;
    pub mod policy;
    pub mod dictionary;
    pub mod models;
    pub mod status;
    pub mod mcp;
    pub mod tidy;
}
/// Pure helpers and file helpers: time, ids, text, paths and atomic writes.
pub mod util {
    pub mod time;
    pub mod ids;
    pub mod text;
    pub mod paths;
    pub mod atomic;
}
/// Setting limits, the settings file and the organisation policy applied to settings.
pub mod settings {
    pub mod limits;
    pub mod store;
    pub mod effective;
}
/// The organisation policy: parsing, merging and reading its sources.
pub mod policy {
    pub mod parse;
    pub mod merge;
    pub mod source_windows;
    pub mod source_macos;
    pub mod reader;
}
/// Microphone devices, capture, resampling and the input level.
pub mod audio {
    pub mod devices;
    pub mod capture;
    pub mod resample;
    pub mod level;
}
/// Speech detection and the cutting of the audio into pieces.
pub mod vad {
    pub mod detector;
    pub mod energy;
    pub mod silero;
    pub mod pieces;
}
/// The speech engine: its trait, the hints, the joining of text and the worker thread.
pub mod engine {
    pub mod engine;
    pub mod hint;
    pub mod join;
    pub mod tcpp;
    pub mod worker;
    pub mod loader;
}
/// Shortcut parsing, press handling, registration and the Wayland binding.
pub mod hotkeys {
    pub mod chord;
    pub mod modifier_monitor;
    pub mod parse;
    pub mod press;
    pub mod register;
    pub mod taken;
    pub mod wayland;
}
/// The model catalogue, fit, checksums, installing, downloading and the model cards.
pub mod models {
    pub mod catalogue;
    pub mod hosts;
    pub mod fit;
    pub mod sysinfo;
    pub mod verify;
    pub mod install;
    pub mod netlog;
    pub mod download;
    pub mod cards;
}
/// The tidy rules: the rule table, the engine that applies it and the file it is kept in.
pub mod tidy {
    pub mod builtin;
    pub mod engine;
    pub mod layout;
    pub mod punctuation;
    pub mod rules;
    pub mod said;
    pub mod store;
    pub mod ops;
    pub mod transfer;
}
/// The word dictionary: entries, replacement, text files, the starter list and the store.
pub mod dictionary {
    pub mod entries;
    pub mod replace;
    pub mod io_text;
    pub mod starter;
    pub mod store;
}
/// Learning from corrections: diffs, sound keys, pairs and the learner.
pub mod learn {
    pub mod diff;
    pub mod soundkey;
    pub mod alike;
    pub mod pairs;
    pub mod learner;
    pub mod store;
}
/// Australian spelling of transcribed text.
pub mod spelling {
    pub mod words;
    pub mod spell;
}
/// Putting text into other apps: the clipboard, keys, decisions and hand-over.
pub mod output {
    pub mod clipboard;
    pub mod keys;
    pub mod decide;
    pub mod handover;
}
/// The focused field: its kinds, the platform probes and the watch window.
pub mod focus {
    pub mod kind;
    pub mod macos;
    pub mod windows;
    pub mod linux;
    pub mod probe;
    pub mod watch;
}
/// Transcript files, the index, retention and the sweep.
pub mod store {
    pub mod files;
    pub mod index;
    pub mod retention;
    pub mod sweeper;
}
/// The MCP servers and their parts: protocol, tools, token, socket, HTTP and host.
pub mod mcp {
    pub mod rpc;
    pub mod tools_def;
    pub mod protocol;
    pub mod tools_run;
    pub mod token;
    pub mod calls;
    pub mod socket;
    pub mod http_check;
    pub mod http;
    pub mod host;
    pub mod servers;
}
/// The app itself: state, windows, tray, recording, flows and the commands for the window.
pub mod app {
    pub mod state;
    pub mod shutdown;
    pub mod events;
    pub mod windows;
    pub mod tray;
    pub mod recorder;
    pub mod finish;
    pub mod handover_flow;
    pub mod learn_flow;
    pub mod settings_flow;
    pub mod background;
    pub mod startup;
    pub mod app_nap;
    pub mod single;
    pub mod commands_transcripts;
    pub mod commands_dictionary;
    pub mod commands_settings;
    pub mod commands_models;
    pub mod commands_tidy;
    pub mod commands_mcp;
    pub mod commands_toast;
}
/// Builds and runs the Echo Voice app: its plugins, its setup, its commands, and the rule that keeps the main window hidden instead of closed.
pub fn run() {
    tauri::Builder::default()
        // Checked against tauri-plugin-single-instance 2.5.5: init takes FnMut(&AppHandle, Vec<String>, String).
        .plugin(tauri_plugin_single_instance::init(app::single::on_second_instance))
        .plugin(hotkeys::register::shortcut_plugin())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_opener::init())
        .setup(app::startup::setup)
        .invoke_handler(tauri::generate_handler![
            app::commands_transcripts::get_status, app::commands_transcripts::list_transcripts,
            app::commands_transcripts::get_transcript, app::commands_transcripts::copy_transcript,
            app::commands_transcripts::copy_text, app::commands_transcripts::discard_transcript,
            app::commands_transcripts::undo_discard, app::commands_transcripts::edit_transcript,
            app::commands_transcripts::toggle_listening, app::commands_transcripts::cancel_listening,
            app::commands_transcripts::paste_last, app::commands_transcripts::delete_all_transcripts,
            app::commands_dictionary::list_dictionary, app::commands_dictionary::add_word,
            app::commands_dictionary::update_word, app::commands_dictionary::delete_word,
            app::commands_dictionary::undo_learned, app::commands_dictionary::import_dictionary,
            app::commands_dictionary::reset_dictionary,
            app::commands_dictionary::export_dictionary, app::commands_dictionary::add_starter_list,
            app::commands_settings::get_settings, app::commands_settings::save_settings,
            app::commands_settings::check_hotkeys, app::commands_settings::list_microphones,
            app::commands_settings::retention_change_count, app::commands_settings::get_about,
            app::commands_settings::open_data_folder, app::commands_settings::finish_first_run,
            app::commands_settings::set_learning_paused, app::commands_settings::accessibility_status,
            app::commands_settings::request_accessibility,
            app::commands_models::get_models, app::commands_models::download_model,
            app::commands_models::pause_download, app::commands_models::import_model,
            app::commands_models::delete_model, app::commands_models::use_model,
            app::commands_tidy::get_tidy_rules, app::commands_tidy::save_tidy_rule,
            app::commands_tidy::delete_tidy_rule, app::commands_tidy::move_tidy_rule,
            app::commands_tidy::reset_tidy_rules, app::commands_tidy::preview_tidy,
            app::commands_tidy::export_tidy_rules, app::commands_tidy::import_tidy_rules,
            app::commands_mcp::get_mcp, app::commands_mcp::set_mcp,
            app::commands_mcp::new_mcp_token,
            app::commands_toast::get_toast, app::commands_toast::toast_copy,
            app::commands_toast::toast_discard, app::commands_toast::toast_hide,
            app::commands_toast::toast_panel, app::commands_toast::toast_fit,
        ])
        .on_window_event(|window, event| {
            // Checked against tauri 2.13: CloseRequested { api, .. } with api.prevent_close(). The main window's own handler also does this and handles the Dock; this one is a backstop.
            if window.label() != "main" {
                return;
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!())
        .map(|app| app.run(|handle, event| {
            // 2026-12-13: every quit crashed ("Echo Voice quit unexpectedly"). ggml's
            // Metal code aborts at process exit if a model still holds graphics memory
            // (ggml_metal_rsets_free asserts no resources are left), so the speech model is let go
            // before the app exits.
            if let tauri::RunEvent::Exit = event {
                app::shutdown::release_models(handle);
            }
        }))
        .unwrap_or_else(|error| eprintln!("Echo Voice could not start: {error}."));
}
