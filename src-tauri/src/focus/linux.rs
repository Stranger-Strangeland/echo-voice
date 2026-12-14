// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/focus/linux.rs
//! Probes the focused field on Linux through AT-SPI, and answers Unknown on every other system.

use crate::focus::kind::{FocusKind, FocusProbe, UnknownProbe, FIELD_TEXT_MAX};
#[cfg(target_os = "linux")]
use atspi::proxy::{accessible::AccessibleProxy, text::TextProxy};
#[cfg(target_os = "linux")]
use atspi::zbus::{export::futures_core::Stream, proxy::CacheProperties};
#[cfg(target_os = "linux")]
use atspi::{AccessibilityConnection, Event, ObjectEvents, ObjectRefOwned, Role, State};
#[cfg(target_os = "linux")]
use std::sync::{Arc, Mutex};

// Checked against atspi 0.30.0 (atspi-common 0.14.0, atspi-proxies 0.14.0, atspi-connection
// 0.14.0) source; not compiled on macOS. The crate has no `get_focused_object`, `Error` or
// `bus_name`: errors are `atspi::AtspiError`, and objects are named by `ObjectRefOwned`.

/// Makes this system's focus probe: an AT-SPI probe on Linux, `UnknownProbe` elsewhere.
pub fn new_probe() -> Box<dyn FocusProbe> {
    #[cfg(target_os = "linux")]
    {
        match within_300ms(atspi::AccessibilityConnection::new()) {
            Some(Ok(connection)) => {
                // AT-SPI has no call that names the focused object, so the probe keeps the
                // object the last "focused" state change named (see `watch_focus`).
                let focused = Focused::default();
                tauri::async_runtime::spawn(watch_focus(connection.clone(), Arc::clone(&focused)));
                Box::new(AtspiProbe { connection, focused })
            }
            // No accessibility bus: every answer is Unknown.
            _ => Box::new(UnknownProbe),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        Box::new(UnknownProbe)
    }
}

#[cfg(target_os = "linux")]
type Focused = Arc<Mutex<Option<ObjectRefOwned>>>;

#[cfg(target_os = "linux")]
struct AtspiProbe {
    connection: AccessibilityConnection,
    focused: Focused,
}

#[cfg(target_os = "linux")]
impl AtspiProbe {
    /// The object the last focus event named, as (bus name, object path).
    fn focused_target(&self) -> Option<(String, String)> {
        let slot = self.focused.lock().ok()?;
        let object = slot.as_ref()?;
        Some((object.name_as_str()?.to_string(), object.path_as_str().to_string()))
    }
}

/// The next item of a pinned stream, or None when it has ended (what `StreamExt::next` gives).
// CHOICE: no futures crate is a direct dependency, so this uses the `futures_core::Stream`
// that atspi's zbus exposes in its `export` module, in place of `StreamExt::next`.
#[cfg(target_os = "linux")]
async fn next_item<S: Stream + Unpin>(stream: &mut S) -> Option<S::Item> {
    std::future::poll_fn(|cx| std::pin::Pin::new(&mut *stream).poll_next(cx)).await
}

/// Follows focus changes for as long as the connection lives, keeping the focused object in
/// `focused`. Until the first focus change after start-up there is none, and the probe says Unknown.
#[cfg(target_os = "linux")]
async fn watch_focus(connection: AccessibilityConnection, focused: Focused) {
    if connection.register_event::<ObjectEvents>().await.is_err() {
        return;
    }
    let mut events = Box::pin(connection.event_stream());
    while let Some(item) = next_item(&mut events).await {
        let Ok(Event::Object(ObjectEvents::StateChanged(change))) = item else {
            continue;
        };
        if change.state != State::Focused {
            continue;
        }
        let Ok(mut slot) = focused.lock() else {
            continue;
        };
        if change.enabled {
            *slot = Some(change.item);
        } else if slot.as_ref() == Some(&change.item) {
            // Focus left the object and no other object has taken it yet. A late "lost" event
            // for an object that is no longer the focused one changes nothing.
            *slot = None;
        }
    }
}

/// Opens the Accessible interface of the object at `bus` and `path`.
#[cfg(target_os = "linux")]
async fn accessible<'a>(
    connection: &'a atspi::zbus::Connection,
    bus: &'a str,
    path: &'a str,
) -> Option<AccessibleProxy<'a>> {
    AccessibleProxy::builder(connection)
        .destination(bus)
        .ok()?
        .path(path)
        .ok()?
        .cache_properties(CacheProperties::No)
        .build()
        .await
        .ok()
}

#[cfg(target_os = "linux")]
impl FocusProbe for AtspiProbe {
    fn focus_kind(&self) -> FocusKind {
        let Some((bus, path)) = self.focused_target() else {
            return FocusKind::Unknown;
        };
        let connection = self.connection.clone();
        // The future owns everything it uses, so it is 'static as `within_300ms` needs.
        let read = async move {
            let object = accessible(connection.connection(), &bus, &path).await?;
            if object.get_role().await.ok()? == Role::PasswordText {
                return Some(FocusKind::Secure);
            }
            let states = object.get_state().await.ok()?;
            Some(if states.contains(State::Editable) {
                FocusKind::Editable
            } else {
                FocusKind::Other
            })
        };
        // Any failure gives Unknown.
        within_300ms(read).flatten().unwrap_or(FocusKind::Unknown)
    }

    fn field_id(&self) -> Option<String> {
        // The bus name and path name the field; no query is needed.
        let (bus, path) = self.focused_target()?;
        Some(format!("{bus}:{path}"))
    }

    fn field_text(&self) -> Option<String> {
        let (bus, path) = self.focused_target()?;
        let connection = self.connection.clone();
        let read = async move {
            let object = accessible(connection.connection(), &bus, &path).await?;
            let states = object.get_state().await.ok()?;
            if !states.contains(State::Editable) {
                return None;
            }
            let text = TextProxy::builder(connection.connection())
                .destination(bus.as_str())
                .ok()?
                .path(path.as_str())
                .ok()?
                .cache_properties(CacheProperties::No)
                .build()
                .await
                .ok()?;
            // Explicit offsets, never more than the limit.
            let count = text.character_count().await.ok()?;
            let end = count.min(i32::try_from(FIELD_TEXT_MAX).unwrap_or(i32::MAX));
            text.get_text(0, end).await.ok()
        };
        // Held in memory only.
        within_300ms(read).flatten()
    }

    fn permitted(&self) -> bool {
        true
    }

    fn ask_permission(&self) -> bool {
        true
    }
}

// CHOICE: the 300 ms limit is applied by running each query on Tauri's async runtime
// and waiting at most 300 ms for its answer; a late answer is treated as a failure.
#[cfg(target_os = "linux")]
fn within_300ms<T: Send + 'static>(
    task: impl std::future::Future<Output = T> + Send + 'static,
) -> Option<T> {
    let (sender, receiver) = std::sync::mpsc::channel();
    tauri::async_runtime::spawn(async move {
        let _ = sender.send(task.await);
    });
    receiver
        .recv_timeout(std::time::Duration::from_millis(300))
        .ok()
}
