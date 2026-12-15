# Architecture

Echo Voice is a Rust core with three small web pages that turns speech into text on the computer, and it sends nothing off the machine.

## The folders

- `src-tauri/src/` is the Rust core: one library crate, `echo_voice_lib`, with the app (`main.rs`) and the MCP bridge (`bin/echo-voice-mcp.rs`).
- Its subfolders each hold one job, such as `audio` and `vad` (capture and pause detection), `engine` (speech), `models`, `dictionary`, `output` (hand-over), `store`, `policy`, `mcp` and `app` (windows, tray and commands).
- `src/` is the TypeScript interface. `tests/` and `src-tauri/tests/` hold the tests. `src-tauri/icons/` holds the icons, `deploy/` the policy templates for IT, and `docs/` these pages and the guide.

## The Rust core and the three web pages

The core's modules are declared only in `src-tauri/src/lib.rs`. The web pages are `index.html` (the main window), `pill.html` (shown while listening) and `toast.html` (the hand-over toast). The pages reach the core only through `src/api/`, which uses `invoke` for commands and `listen` for events.

## File kinds

Every Rust file has one kind:

- `pure`: no files, clock, threads, network or operating system calls. It takes inputs and returns new values.
- `io`: may use files, the clock and threads.
- `os`: calls the operating system's APIs, behind a `cfg` for each system.
- `tauri`: uses `AppHandle`, windows, events, tray or plugins.
- `net`: the one file that may use the network.
- `bin`: a program's `main`.

Pure logic stays apart from input and output, so the tests need no microphone, model, window, clipboard or network.

## The recording pipeline

1. **Start.** The hotkey, tray, window button or `echo-voice toggle` starts listening. The microphone opens and the pill shows.
2. **Audio loop.** This runs on its own thread, which owns the capture. Audio is made mono, resampled to 16 kHz and cut into 30 ms frames. A pause detector and a cutter turn speech into pieces, and the engine worker transcribes them in order.
3. **Stop.** The person stops it, or the time limit does. The last piece is flushed and the worker finishes.
4. **Finishing.** The texts are joined, then the dictionary, spelling and the tidy rules are applied, and the dictionary once more after tidying. The transcript is written to disk.
5. **Hand-over.** The text is pasted into an editable field when the focus allows. Otherwise the toast appears, with Copy, Show and Discard.

Audio is held in memory and then dropped. It is never written to disk.

## State and events

`app/state.rs` holds `AppState`, the shared state, as `Arc` and `Mutex` fields. A lock is held only for a short read or write, never across a model run, a multi-file write or a sleep.

The core sends events to the windows, such as `ev-status`, `ev-pill`, `ev-toast`, `ev-transcript` and `ev-settings`. A failing command returns a plain sentence that the window shows as it is.

## Why the network is in one file

Only `src-tauri/src/models/download.rs` may use the network, and only to the hosts in the model list, and only after the person clicks Download. No other file uses an HTTP client. Keeping the one network path in one file means the rule can be checked in one place.
