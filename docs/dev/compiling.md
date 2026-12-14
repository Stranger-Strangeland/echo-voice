# Compiling and testing

This page covers what to install, how to build and run Echo Voice from its source, how to run the tests, and what to settle before you trust a build.

## What to install

Install these on each system before the first build.

- **Rust**, the stable toolchain, with the Rust 2021 edition.
- **Node**, with npm, for the window code and the build scripts.
- **C and C++ build tools** for your system.
- **Windows:** the Microsoft Edge WebView2 Runtime. The installer never downloads it, so it must be on the machine first.
- **macOS:** when you run the app, grant the Accessibility and Microphone permissions. An ad hoc signed build loses them on every rebuild.
- **Linux:** the WebKitGTK and ALSA development packages from your distribution, and `rsvg-convert` (from librsvg) for the icons.

On macOS, the icon script uses `rsvg-convert` if it is installed, and otherwise a small Swift renderer. If neither is available, it stops with "Install librsvg (rsvg-convert) to build the icons."

## Build steps

Run these from the project root, in order.

1. `npm install` installs the packages for the window and the tools.
2. Download the two bundled model files into `src-tauri/resources/models/`: `whisper-large-v3-turbo/whisper-large-v3-turbo-Q4_K_M.gguf` (its address and SHA-256 sum are in `src-tauri/src/models/catalogue.rs`) and `silero-vad/silero-vad-v6.2-F32.gguf` (from transcribe.cpp's `handy-computer/silero-vad-v6.2-gguf`). Check each file's SHA-256 sum before you build. The Inter font and the icons are already in the repository.
3. In `src-tauri`, run `cargo build --bin echo-voice-mcp`. Copy the program to `src-tauri/binaries/echo-voice-mcp-<target triple>`. Get the triple from the `host:` line of `rustc -vV`.
4. `npm run tauri dev` starts the app in development.

Crate versions were checked on 2026-12-12; `Cargo.lock` fixes the exact ones.

## Settling the CHECK lines first

Several crate calls were written from memory or documentation. Settle these before you trust a build.

- Search the source for `// CHECK:`. Each line names an API to confirm against the crate version in use. Fix the call, then remove the comment.
- Search for `// CHOICE:` and `// NOTE:`. The first marks small open details; the second notes a known gap in a file.

## Filling the model checksums

Every SHA-256 sum in the model list is "CHECK" until it is filled in. Until then, nothing can be downloaded or imported, because each file is checked against its sum. Fill in the real sum of each model file, then test a download.

## Running the tests

- `cargo test` runs the Rust integration tests in `src-tauri/tests/`.
- `npm test` runs the Vitest tests for the pure window code.
- No test opens a microphone, a model, a window, the clipboard or the network.
- Run both suites before you trust a build. Do not assume they pass.
