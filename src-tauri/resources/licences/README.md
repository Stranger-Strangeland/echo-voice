# Licences of what Echo Voice ships

Echo Voice itself is licensed under the GPL-3.0-only; see `LICENSE` and `NOTICE` at the top of the source. This folder goes into every installer and holds the licence texts of everything else the app ships.

| Folder or file | What it covers |
|---|---|
| `THIRD-PARTY-NOTICES.md` | Every Rust crate built into the app, with its licence text. Made by cargo-about; see `docs/dev/compiling.md`. |
| `transcribe-cpp/` | transcribe.cpp's licence, and its list of the C++ code it carries (ggml, miniz, Silero VAD). |
| `whisper-large-v3-turbo/` | The bundled Whisper model: OpenAI's MIT licence, and a note on its conversion to GGUF. |
| `silero-vad/` | The bundled Silero VAD model: its MIT licence, and a note on its conversion to GGUF. |
| `tauri-apps-api/` | The `@tauri-apps/api` package in the window code (MIT or Apache 2.0). |
| `inter/` | The Inter font (SIL Open Font Licence 1.1). |

Models you download from inside the app are not shipped with it; each one's licence is shown beside it in the model list.
