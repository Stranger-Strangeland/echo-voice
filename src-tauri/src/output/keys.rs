// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/output/keys.rs
//! Sends the paste keystroke and types text out as keystrokes, through enigo.

use std::sync::OnceLock;

use enigo::{Direction, Enigo, Key, Keyboard, Settings};

// 2026-12-13 (maintainer's first dictation crashed the app). On macOS, enigo looks up the
// keyboard layout (TSMGetInputSourceProperty) to find the key for a character, and macOS stops any app
// that asks from a thread other than the main one (dispatch_assert_queue, EXC_BREAKPOINT). The paste
// runs on the recording thread, so every keystroke now runs on the main thread: at once when already
// there (the paste-last hotkey and the window's commands), otherwise handed to it and waited for.

/// Runs a job on the app's main thread; returns false when it could not be handed over.
pub type MainRunner = Box<dyn Fn(Box<dyn FnOnce() + Send>) -> bool + Send + Sync>;

static MAIN_RUNNER: OnceLock<MainRunner> = OnceLock::new();

/// Set once at start-up from the app's handle (`AppHandle::run_on_main_thread`).
pub fn set_main_runner(runner: MainRunner) {
    let _ = MAIN_RUNNER.set(runner);
}

/// How long a keystroke job may wait for the main thread.
const MAIN_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

#[cfg(target_os = "macos")]
fn on_main_thread() -> bool {
    extern "C" {
        // libSystem: non-zero on the process's main thread.
        fn pthread_main_np() -> std::ffi::c_int;
    }
    unsafe { pthread_main_np() != 0 }
}

/// Runs keyboard work on the main thread on macOS; elsewhere, and with no runner set (tests), here.
fn on_main<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    #[cfg(target_os = "macos")]
    if !on_main_thread() {
        if let Some(run) = MAIN_RUNNER.get() {
            let (send, answer) = std::sync::mpsc::channel();
            if !run(Box::new(move || {
                let _ = send.send(work());
            })) {
                return Err("The keyboard could not be used. Try again.".to_string());
            }
            return answer
                .recv_timeout(MAIN_WAIT)
                .map_err(|_| "The keyboard did not answer. Try again.".to_string())?;
        }
    }
    work()
}

/// Sends the paste keystroke: Command+V on macOS, Control+V elsewhere.
///
/// On failure: "The paste keystroke was refused."
pub fn send_paste_keystroke() -> Result<(), String> {
    wait_for_modifiers_up();
    on_main(paste_keystroke_here)
}

fn paste_keystroke_here() -> Result<(), String> {
    let mut enigo = make_enigo()?;
    // Checked in enigo 0.6.1 keycodes.rs: Key::Meta is the command key on macOS (Key::Command is deprecated).
    let modifier = if cfg!(target_os = "macos") { Key::Meta } else { Key::Control };
    // Checked in enigo 0.6.1 keycodes.rs: Key::Unicode(char) exists on every platform.
    let v = Key::Unicode('v');
    press_key(&mut enigo, modifier, Direction::Press)?;
    press_key(&mut enigo, v, Direction::Click)?;
    press_key(&mut enigo, modifier, Direction::Release)?;
    Ok(())
}

/// Splits a text into the lines to type: a line break (also "\r\n" and a lone "\r") separates lines.
pub fn type_lines(text: &str) -> Vec<&str> {
    // Checked 2026-12-14: `str::lines` also splits on "\r\n" but drops a last empty line, so the split is done by hand.
    let mut lines = Vec::new();
    let mut start = 0;
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\n' => {
                lines.push(&text[start..i]);
                start = i + 1;
            }
            b'\r' => {
                lines.push(&text[start..i]);
                if bytes.get(i + 1) == Some(&b'\n') {
                    i += 1;
                }
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    lines.push(&text[start..]);
    lines
}

/// Types the text out as keystrokes, as if the person typed it.
///
/// 2026-12-14 (maintainer, caught by it in a chat box): a line break is typed as Shift+Return, not
/// Return. In a chat box a plain Return sends the message; most chat boxes and editors take Shift+Return as
/// a new line without sending.
///
/// On failure: "The text could not be typed out."
pub fn type_text(text: &str) -> Result<(), String> {
    wait_for_modifiers_up();
    let text = text.to_string();
    on_main(move || {
        let mut enigo = make_enigo()?;
        let failed = || "The text could not be typed out.".to_string();
        for (index, line) in type_lines(&text).into_iter().enumerate() {
            if index > 0 {
                // Checked in enigo 0.6.1 keycodes.rs: Key::Shift and Key::Return exist on every platform.
                enigo.key(Key::Shift, Direction::Press).map_err(|_| failed())?;
                let clicked = enigo.key(Key::Return, Direction::Click);
                // Shift is let go even when the Return failed, so it is not left held down.
                let released = enigo.key(Key::Shift, Direction::Release);
                clicked.map_err(|_| failed())?;
                released.map_err(|_| failed())?;
            }
            if !line.is_empty() {
                // Checked in enigo 0.6.1 lib.rs: Keyboard::text(&mut self, &str) -> InputResult<()>.
                enigo.text(line).map_err(|_| failed())?;
            }
        }
        Ok(())
    })
}

fn make_enigo() -> Result<Enigo, String> {
    // Checked in enigo 0.6.1: Enigo::new(&Settings) -> Result<Enigo, NewConError>.
    // 2026-12-13: enigo's default settings open the system Accessibility prompt
    // every time the app is not trusted, which raised a dialog on each paste. Echo Voice checks
    // trust itself (focus::permitted) and says so in its own words, so the prompt is turned off.
    // Checked in enigo 0.6.1 lib.rs: `Settings::open_prompt_to_get_permissions: bool` is on every
    // system and only acted on in macOS.
    let settings = Settings {
        open_prompt_to_get_permissions: false,
        ..Settings::default()
    };
    Enigo::new(&settings)
        .map_err(|_| "The keyboard could not be used. Try again.".to_string())
}

fn press_key(enigo: &mut Enigo, key: Key, direction: Direction) -> Result<(), String> {
    // Checked in enigo 0.6.1 lib.rs: Keyboard::key(&mut self, Key, Direction) takes the key by value.
    enigo.key(key, direction)
        .map_err(|_| "The paste keystroke was refused.".to_string())
}

/// How long to wait at most for the person to let go of the shortcut's modifier keys.
const MODIFIER_WAIT_MS: u64 = 1_500;

/// Waits until no modifier key (Shift, Control, Option, Command) is held, for at most 1.5 s.
///
/// 2026-12-14 (maintainer: "Option-Command-V does nothing"). Paste last runs while the person
/// still holds the shortcut's ⌥ and ⌘, so the synthetic ⌘V reached the app as ⌥⌘V, which is not a
/// paste. Waiting for the keys to come up makes the keystroke a plain ⌘V. Typing out had the same fault.
fn wait_for_modifiers_up() {
    #[cfg(target_os = "macos")]
    {
        // Checked in objc2-app-kit 0.3.2 (generated/NSEvent.rs): NSEvent::modifierFlags_class() is the
        // class method `+[NSEvent modifierFlags]`, the keys held now; Shift 1<<17, Control 1<<18,
        // Option 1<<19, Command 1<<20.
        use objc2_app_kit::{NSEvent, NSEventModifierFlags};
        let held = NSEventModifierFlags::Shift.0
            | NSEventModifierFlags::Control.0
            | NSEventModifierFlags::Option.0
            | NSEventModifierFlags::Command.0;
        let start = std::time::Instant::now();
        let mut waited = false;
        while NSEvent::modifierFlags_class().0 & held != 0 {
            if start.elapsed() >= std::time::Duration::from_millis(MODIFIER_WAIT_MS) {
                break;
            }
            waited = true;
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        if waited {
            // A moment for the key-up to reach the app in front before the paste arrives.
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
    }
}
