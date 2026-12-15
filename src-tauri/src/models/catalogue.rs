// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/models/catalogue.rs
//! The fixed catalogue of speech models offered by Echo Voice.

use crate::types::models::{HintKind, LeftOut, ModelFile, ModelInfo, ModelRole};

/// The speech model included with Echo Voice and selected by default.
pub const DEFAULT_MODEL_ID: &str = "whisper-large-v3-turbo";

/// The plain-language explanation shown above the model cards.
pub const PARAMETERS_NOTE: &str =
    "Parameters are the numbers a model learned. More usually means more accurate, bigger and slower.";

/// One download file. `sha256` is the SHA-256 of the whole file, lower-case hex, as Hugging Face
/// publishes it for the file (checked 2026-12-12); "CHECK" means not known yet.
fn model_file(name: &str, url: &str, bytes: u64, sha256: &str) -> ModelFile {
    ModelFile {
        name: name.to_string(),
        url: url.to_string(),
        bytes,
        sha256: sha256.to_string(),
    }
}

/// All offered models in catalogue order, with their published details and download files.
pub fn catalogue() -> Vec<ModelInfo> {
    vec![
        ModelInfo {
            id: "whisper-large-v3-turbo".to_string(),
            name: "Whisper Large".to_string(),
            role: ModelRole::Speech,
            made_in: "USA (OpenAI)".to_string(),
            parameters: "809 million".to_string(),
            download_bytes: 536_069_696,
            disk_bytes: 536_069_696,
            memory_bytes: 1_500_000_000,
            good_for: "Everyday dictation. Reads your dictionary before it listens, so new names come out right sooner".to_string(),
            speed: "A phrase appears about a second after each pause".to_string(),
            au_wer_percent: Some(4.7),
            licence: "MIT".to_string(),
            language: "English".to_string(),
            languages: Vec::new(),
            streams: false,
            hint: HintKind::Prompt,
            preview: false,
            bundled: true,
            measured: false,
            // Maintainer's choice, 2026-12-12: transcribe.cpp's own 4-bit file (Q4_K_M). The sum was worked out
            // from the bundled file and matches the one Hugging Face publishes.
            files: vec![model_file("whisper-large-v3-turbo-Q4_K_M.gguf", "https://huggingface.co/handy-computer/whisper-large-v3-turbo-gguf/resolve/main/whisper-large-v3-turbo-Q4_K_M.gguf", 536_069_696, "c6e172d0074f0fa9440b88247854b50643cd4bb58b8515c797bbed16d858c7df")],
        },
        ModelInfo {
            id: "cohere-transcribe-2".to_string(),
            name: "Cohere Transcribe 2".to_string(),
            role: ModelRole::Speech,
            made_in: "Canada (Cohere)".to_string(),
            parameters: "2 billion".to_string(),
            download_bytes: 1_404_711_296,
            disk_bytes: 1_404_711_296,
            memory_bytes: 3_000_000_000,
            good_for: "The most accurate on Australian voices. Best on a newer computer with 8 GB of memory or more".to_string(),
            speed: "A little slower than Whisper Large".to_string(),
            au_wer_percent: Some(2.8),
            licence: "Apache 2.0".to_string(),
            language: "English".to_string(),
            languages: Vec::new(),
            streams: false,
            hint: HintKind::None,
            preview: false,
            bundled: false,
            measured: false,
            // Address, size and sum checked against Hugging Face, 2026-12-15. transcribe.cpp's own conversion: the
            // earlier file (cstr/cohere-transcribe-2.0-GGUF) was made for another engine and does not load here.
            files: vec![model_file("cohere-transcribe-2.0-Q4_K_M.gguf", "https://huggingface.co/handy-computer/cohere-transcribe-2.0-gguf/resolve/main/cohere-transcribe-2.0-Q4_K_M.gguf", 1_404_711_296, "27ce7f9d9a69bf00353e8d69a17a4a79f070fad993a3e836ab76514589da8890")],
        },
        ModelInfo {
            id: "parakeet-tdt-0.6b-v3".to_string(),
            name: "Parakeet".to_string(),
            role: ModelRole::Speech,
            made_in: "USA (NVIDIA)".to_string(),
            parameters: "600 million".to_string(),
            download_bytes: 739_508_576,
            disk_bytes: 739_508_576,
            memory_bytes: 1_300_000_000,
            good_for: "Older or slower computers with no graphics card".to_string(),
            speed: "The fastest of the English models".to_string(),
            au_wer_percent: Some(5.8),
            licence: "CC-BY-4.0".to_string(),
            language: "English".to_string(),
            languages: Vec::new(),
            streams: false,
            hint: HintKind::None,
            preview: false,
            bundled: false,
            measured: false,
            // Address, size and sum checked against Hugging Face, 2026-12-12.
            files: vec![model_file("parakeet-tdt-0.6b-v3-Q8_0.gguf", "https://huggingface.co/handy-computer/parakeet-tdt-0.6b-v3-gguf/resolve/main/parakeet-tdt-0.6b-v3-Q8_0.gguf", 739_508_576, "5859f77944efcd8eafa23a6350731960b2b55b2203df51f319665c807d802cc7")],
        },
        ModelInfo {
            id: "nemotron-streaming-en-0.6b".to_string(),
            name: "Nemotron Streaming".to_string(),
            role: ModelRole::Speech,
            made_in: "USA (NVIDIA)".to_string(),
            parameters: "600 million".to_string(),
            download_bytes: 729_650_176,
            disk_bytes: 729_650_176,
            memory_bytes: 1_300_000_000,
            good_for: "Seeing each word as you say it".to_string(),
            speed: "Words appear as you speak".to_string(),
            au_wer_percent: None,
            licence: "NVIDIA Open Model Licence".to_string(),
            language: "English".to_string(),
            languages: Vec::new(),
            streams: true,
            hint: HintKind::None,
            preview: false,
            bundled: false,
            measured: false,
            // Address, size and sum checked against Hugging Face, 2026-12-12.
            files: vec![model_file("nemotron-speech-streaming-en-0.6b-Q8_0.gguf", "https://huggingface.co/handy-computer/nemotron-speech-streaming-en-0.6b-gguf/resolve/main/nemotron-speech-streaming-en-0.6b-Q8_0.gguf", 729_650_176, "90d8c89714cd31efc88be62a40c6b2bea57e0cc2063af1ffe2c28f1a228ca110")],
        },
        ModelInfo {
            id: "kb-whisper-large".to_string(),
            name: "KB-Whisper Large".to_string(),
            role: ModelRole::Speech,
            made_in: "Sweden (National Library of Sweden, KBLab); built on Whisper, USA".to_string(),
            parameters: "1.5 billion".to_string(),
            download_bytes: 1_081_140_203,
            disk_bytes: 1_081_140_203,
            memory_bytes: 2_500_000_000,
            good_for: "Swedish speech: about half the errors of OpenAI's own Whisper on Swedish".to_string(),
            speed: "Slower than Whisper Large".to_string(),
            au_wer_percent: None,
            licence: "Apache 2.0".to_string(),
            language: "Swedish".to_string(),
            languages: Vec::new(),
            streams: false,
            hint: HintKind::Prompt,
            preview: false,
            bundled: false,
            measured: false,
            // Address, size and sum checked against Hugging Face, 2026-12-12.
            // whisper.cpp's .bin format: transcribe.cpp 0.6 loads it (src/transcribe-bin-loader.h, Q5_0 included).
            files: vec![model_file("ggml-model-q5_0.bin", "https://huggingface.co/KBLab/kb-whisper-large/resolve/main/ggml-model-q5_0.bin", 1_081_140_203, "6d2863812d7410322bb7d8647a5c7260761300fa946714c9ed66d22bb30bcb19")],
        },
        ModelInfo {
            id: "nordlyd-asr-qwen-1.7b".to_string(),
            name: "Nordlyd ASR Qwen 1.7B".to_string(),
            role: ModelRole::Speech,
            made_in: "Norway (National Library of Norway, NbAiLab); built on Qwen3-ASR, China".to_string(),
            parameters: "2 billion".to_string(),
            download_bytes: 2_185_030_880,
            disk_bytes: 2_185_030_880,
            memory_bytes: 3_500_000_000,
            good_for: "Norwegian speech in Bokmål; can also turn Norwegian speech into English text. A preview release".to_string(),
            speed: "About as fast as Cohere Transcribe 2".to_string(),
            au_wer_percent: None,
            licence: "Apache 2.0".to_string(),
            language: "Norwegian".to_string(),
            // Nynorsk is left out: transcribe.cpp 0.6 has no language code that asks Qwen3-ASR for it.
            languages: vec!["nb".to_string(), "nb-en".to_string()],
            streams: false,
            hint: HintKind::None,
            preview: true,
            bundled: false,
            measured: false,
            // Address, size and sum checked against Hugging Face, 2026-12-12.
            files: vec![model_file("nordlyd-asr-qwen17b-dec26preview-Q8_0.gguf", "https://huggingface.co/icebit-app/nordlyd-asr-qwen17b-dec26preview-gguf/resolve/main/nordlyd-asr-qwen17b-dec26preview-Q8_0.gguf", 2_185_030_880, "0df54b4b0b27108316e71a55c28b5f594997dbccfb72698e5d8d5228ffffcdb4")],
        },
    ]
}

/// Models considered but not offered, in the order shown beneath the model cards.
pub fn left_out() -> Vec<LeftOut> {
    vec![
        LeftOut {
            name: "Qwen3-TTS".to_string(),
            made_in: "China".to_string(),
            reason: "Reads text aloud; it does not transcribe, so Echo Voice has no use for it.".to_string(),
        },
        LeftOut {
            name: "MERaLiON-2-10B and MERaLiON-3-10B".to_string(),
            made_in: "Singapore".to_string(),
            reason: "They need Python, PyTorch and about 20 GB of memory, and there is no version yet that Echo Voice can run. They may be added when there is.".to_string(),
        },
    ]
}

/// The catalogue entry with the given id, or None when the id is unknown.
pub fn find_model(id: &str) -> Option<ModelInfo> {
    catalogue().into_iter().find(|model| model.id == id)
}

/// The speech models in catalogue order.
pub fn speech_models() -> Vec<ModelInfo> {
    catalogue().into_iter().filter(|model| model.role == ModelRole::Speech).collect()
}

/// Whether the model uses English, defaulting to true for an unknown id.
pub fn is_english(id: &str) -> bool {
    find_model(id).map(|model| model.language == "English").unwrap_or(true)
}
