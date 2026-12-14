# Compiling and testing

This page covers what to install, how to build and run Echo Voice from its source, how to run the tests, and what to settle before you trust a build.

## What to install

Install these on each system before the first build.

- **Rust**, the stable toolchain, with the Rust 2021 edition.
- **Node**, with npm, for the window code and the build scripts.
- **C and C++ build tools** for your system.
- **Windows:** the Microsoft Edge WebView2 Runtime. The installer never downloads it, so it must be on the machine first.
- **macOS:** when you run the app, grant the Accessibility and Microphone permissions. An ad hoc signed build loses them on every rebuild. To sign with your own certificate, set the `APPLE_SIGNING_IDENTITY` environment variable for `npm run tauri build`; it overrides `signingIdentity` in `tauri.conf.json`.
- **Linux:** the WebKitGTK and ALSA development packages from your distribution.

## Build steps

Run these from the project root, in order.

1. `npm install` installs the packages for the window and the tools.
2. Download the two bundled model files into `src-tauri/resources/models/`: `whisper-large-v3-turbo/whisper-large-v3-turbo-Q4_K_M.gguf` (its address and SHA-256 sum are in `src-tauri/src/models/catalogue.rs`) and `silero-vad/silero-vad-v6.2-F32.gguf` (from transcribe.cpp's `handy-computer/silero-vad-v6.2-gguf`). Check each file's SHA-256 sum before you build. The Inter font and the icons are already in the repository.
3. Get your target triple from the `host:` line of `rustc -vV`. Put a placeholder at `src-tauri/binaries/echo-voice-mcp-<target triple>` first (any small file will do), because Tauri checks that this file exists before it builds anything. Then, in `src-tauri`, run `cargo build --bin echo-voice-mcp` and copy the program it makes (`src-tauri/target/debug/echo-voice-mcp`) over the placeholder.
4. `npm run tauri dev` starts the app in development.

`src-tauri/Cargo.lock` and `package-lock.json` fix the exact versions.

## Markers in the source

- `// CHECK:` marks a call or setting still to be confirmed against the version in use. None remain.
- `// CHOICE:` marks a small detail chosen where the design left it open.
- `// NOTE:` notes a known gap in a file.

## Running the tests

- `cargo test` runs the Rust integration tests in `src-tauri/tests/`.
- `npm test` runs the Vitest tests for the pure window code.
- No test opens a microphone, a model, a window, the clipboard or the network.
- Last run on 2026-12-14, on macOS (Apple silicon): `cargo test` 355 passed, 0 failed; `npm test` 128 passed, 0 failed.

## Licence notices

`src-tauri/resources/licences/` goes into every installer, with the licence texts of everything Echo Voice ships (its `README.md` lists them). When the Rust dependencies change, make the crate list again, in `src-tauri`:

```sh
cargo install cargo-about --locked --features cli   # once
cargo about generate about.hbs -o resources/licences/THIRD-PARTY-NOTICES.md
```

cargo-about stops if a crate's licence is not in the `accepted` list in `about.toml`. Read that licence before you add it to the list.
