// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/hotkeys/chord.rs
//! Tells when a modifier-only shortcut (a chord such as Control+Shift) is pressed and released.
//!
//! The tracker knows nothing about the system: it is told when the set of held modifiers changes and when
//! a key that is not a modifier goes down, and it says when a chord has been pressed, released or cancelled.
//! The macOS event monitor (`modifier_monitor.rs`) feeds it.

/// How long the exact modifiers must stay down before the chord counts as pressed. This lets two modifiers
/// that are pressed a few milliseconds apart settle, and lets a key such as the T of Control+Shift+T arrive
/// first, so that shortcut never starts a chord.
pub const SETTLE_MS: i64 = 120;

/// Which hand's key a shortcut asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Either hand's key will do. This is what a plain "Control" means.
    Either,
    /// Only the left key.
    Left,
    /// Only the right key.
    Right,
}

/// Which of one modifier's two keys are held.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sides {
    pub left: bool,
    pub right: bool,
}

impl Sides {
    /// True when either key is held.
    pub fn any(&self) -> bool {
        self.left || self.right
    }
}

/// The modifier keys held right now, each with its left and right key told apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Held {
    pub control: Sides,
    pub alt: Sides,
    pub shift: Sides,
    pub command: Sides,
}

impl Held {
    /// True when no modifier key is held.
    pub fn is_empty(&self) -> bool {
        !(self.control.any() || self.alt.any() || self.shift.any() || self.command.any())
    }
}

/// A modifier-only shortcut: each modifier is not wanted (None), or wanted on one side or either.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Chord {
    pub control: Option<Side>,
    pub alt: Option<Side>,
    pub shift: Option<Side>,
    pub command: Option<Side>,
}

/// Does one wanted modifier agree with the keys held for it? A side that is not wanted must not be held, so
/// "LeftControl" is not met by the right Control key, nor by both.
fn want_met(want: Option<Side>, held: Sides) -> bool {
    match want {
        None => !held.any(),
        Some(Side::Either) => held.any(),
        Some(Side::Left) => held.left && !held.right,
        Some(Side::Right) => held.right && !held.left,
    }
}

/// Can one hand's key satisfy both wishes at once? None (not wanted) only agrees with None.
fn wants_overlap(a: Option<Side>, b: Option<Side>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => x == Side::Either || y == Side::Either || x == y,
        _ => false,
    }
}

impl Chord {
    /// How many modifiers the chord needs.
    pub fn count(&self) -> usize {
        [self.control, self.alt, self.shift, self.command].iter().filter(|want| want.is_some()).count()
    }

    /// True when exactly the wanted modifier keys are held: no other modifier, and no key on the wrong side.
    pub fn matches(&self, held: &Held) -> bool {
        want_met(self.control, held.control)
            && want_met(self.alt, held.alt)
            && want_met(self.shift, held.shift)
            && want_met(self.command, held.command)
    }

    /// True when some set of held keys would satisfy both chords: "Control+Shift" overlaps
    /// "LeftControl+LeftShift", but "LeftControl+LeftShift" and "RightControl+RightShift" do not overlap.
    pub fn overlaps(&self, other: &Chord) -> bool {
        wants_overlap(self.control, other.control)
            && wants_overlap(self.alt, other.alt)
            && wants_overlap(self.shift, other.shift)
            && wants_overlap(self.command, other.command)
    }

    /// Reads the modifiers of a shortcut such as "Control+Shift" or "LeftControl+LeftShift"; None when it has a key
    /// or fewer than two modifiers.
    pub fn from_shortcut(shortcut: &str) -> Option<Chord> {
        let (control, alt, shift, command) = crate::hotkeys::parse::chord_modifiers(shortcut)?;
        Some(Chord { control, alt, shift, command })
    }
}

/// The raw bits of an AppKit event's modifier flags, and what each means.
///
/// Checked in objc2-app-kit 0.3.2 (NSEvent.rs): `NSEventModifierFlags` is a transparent wrapper of the raw
/// `NSUInteger`, with Shift = 1<<17, Control = 1<<18, Option = 1<<19 and Command = 1<<20, and its public field `.0`
/// keeps every bit, the low device-dependent ones too. The crate does not name the device-dependent bits. The values
/// below are the ones Apple's IOLLEvent.h gives (NX_DEVICELCTLKEYMASK and the rest), as recorded when this was written: not
/// checked in the crate, and for a person to confirm on a real keyboard.
pub mod raw {
    pub const SHIFT: u64 = 1 << 17;
    pub const CONTROL: u64 = 1 << 18;
    pub const OPTION: u64 = 1 << 19;
    pub const COMMAND: u64 = 1 << 20;

    pub const LEFT_CONTROL: u64 = 0x0001;
    pub const LEFT_SHIFT: u64 = 0x0002;
    pub const RIGHT_SHIFT: u64 = 0x0004;
    pub const LEFT_COMMAND: u64 = 0x0008;
    pub const RIGHT_COMMAND: u64 = 0x0010;
    pub const LEFT_OPTION: u64 = 0x0020;
    pub const RIGHT_OPTION: u64 = 0x0040;
    pub const RIGHT_CONTROL: u64 = 0x2000;

    /// The key codes of a FlagsChanged event (kVK_Shift 56, kVK_RightShift 60 and so on).
    pub const KEY_LEFT_SHIFT: u16 = 56;
    pub const KEY_RIGHT_SHIFT: u16 = 60;
    pub const KEY_LEFT_CONTROL: u16 = 59;
    pub const KEY_RIGHT_CONTROL: u16 = 62;
    pub const KEY_LEFT_OPTION: u16 = 58;
    pub const KEY_RIGHT_OPTION: u16 = 61;
    pub const KEY_LEFT_COMMAND: u16 = 55;
    pub const KEY_RIGHT_COMMAND: u16 = 54;
}

/// The keys held for one modifier. `generic` is the modifier's own flag, `left_bit` and `right_bit` are its
/// device-dependent bits, `left_code` and `right_code` its key codes.
///
/// A keyboard that does not report the device bits (some remote and virtual keyboards) leaves the side unknown.
/// The key code of the event then says which key moved, and the earlier state says what else was held. When even
/// that does not tell, both sides are marked held: a plain shortcut still works, and a sided one never fires on a guess.
fn sides_from(
    flags: u64,
    key_code: u16,
    generic: u64,
    left_bit: u64,
    right_bit: u64,
    left_code: u16,
    right_code: u16,
    previous: Sides,
) -> Sides {
    if flags & generic == 0 {
        return Sides::default();
    }
    let left = flags & left_bit != 0;
    let right = flags & right_bit != 0;
    if left || right {
        return Sides { left, right };
    }
    let mut guess = previous;
    if key_code == left_code {
        guess.left = !guess.left;
    } else if key_code == right_code {
        guess.right = !guess.right;
    }
    if guess.any() {
        guess
    } else {
        Sides { left: true, right: true }
    }
}

/// Works out which modifier keys are held from the raw flags and key code of a FlagsChanged event.
/// `previous` is what was held before the event.
pub fn held_from_flags(flags: u64, key_code: u16, previous: &Held) -> Held {
    Held {
        control: sides_from(
            flags, key_code, raw::CONTROL, raw::LEFT_CONTROL, raw::RIGHT_CONTROL,
            raw::KEY_LEFT_CONTROL, raw::KEY_RIGHT_CONTROL, previous.control,
        ),
        alt: sides_from(
            flags, key_code, raw::OPTION, raw::LEFT_OPTION, raw::RIGHT_OPTION,
            raw::KEY_LEFT_OPTION, raw::KEY_RIGHT_OPTION, previous.alt,
        ),
        shift: sides_from(
            flags, key_code, raw::SHIFT, raw::LEFT_SHIFT, raw::RIGHT_SHIFT,
            raw::KEY_LEFT_SHIFT, raw::KEY_RIGHT_SHIFT, previous.shift,
        ),
        command: sides_from(
            flags, key_code, raw::COMMAND, raw::LEFT_COMMAND, raw::RIGHT_COMMAND,
            raw::KEY_LEFT_COMMAND, raw::KEY_RIGHT_COMMAND, previous.command,
        ),
    }
}

/// What the tracker reports for one change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChordOutput<R> {
    /// The chord has been held, alone, for the settle time.
    Press(R),
    /// One of the chord's modifiers was let go, or another was added.
    Release(R),
    /// A key was pressed while the chord was down, so the chord was a mistake (Control+Shift+T).
    Cancel(R),
}

/// Follows the held modifiers and finds chords among them.
pub struct ChordTracker<R: Copy + PartialEq> {
    chords: Vec<(Chord, R)>,
    held: Held,
    /// True from a key press made while modifiers were down until every modifier is let go.
    blocked: bool,
    /// The chord waiting out its settle time: (index, time it counts as pressed).
    pending: Option<(usize, i64)>,
    /// The chord now counted as pressed.
    active: Option<usize>,
}

impl<R: Copy + PartialEq> ChordTracker<R> {
    /// Makes a tracker with no chords and nothing held.
    pub fn new() -> ChordTracker<R> {
        ChordTracker { chords: Vec::new(), held: Held::default(), blocked: false, pending: None, active: None }
    }

    /// Replaces the chords. A chord that was pressed is released first, so the recorder is not left holding.
    pub fn set_chords(&mut self, chords: Vec<(Chord, R)>) -> Vec<ChordOutput<R>> {
        let mut out = Vec::new();
        if let Some(index) = self.active.take() {
            out.push(ChordOutput::Release(self.chords[index].1));
        }
        self.pending = None;
        self.chords = chords;
        out
    }

    /// The time the tracker next needs to be asked the time, or None when it is not waiting for anything.
    pub fn next_deadline(&self) -> Option<i64> {
        self.pending.map(|(_, deadline)| deadline)
    }

    /// The held modifiers changed.
    pub fn on_flags(&mut self, now_ms: i64, held: Held) -> Vec<ChordOutput<R>> {
        let mut out = Vec::new();
        self.held = held;
        if let Some(index) = self.active {
            if !self.chords[index].0.matches(&held) {
                self.active = None;
                out.push(ChordOutput::Release(self.chords[index].1));
            }
        }
        if let Some((index, _)) = self.pending {
            if !self.chords[index].0.matches(&held) {
                self.pending = None;
            }
        }
        if held.is_empty() {
            self.blocked = false;
            return out;
        }
        if self.active.is_none() && self.pending.is_none() && !self.blocked {
            if let Some(index) = self.chords.iter().position(|(chord, _)| chord.matches(&held)) {
                self.pending = Some((index, now_ms + SETTLE_MS));
            }
        }
        out
    }

    /// A key that is not a modifier went down.
    pub fn on_key(&mut self) -> Vec<ChordOutput<R>> {
        let mut out = Vec::new();
        self.pending = None;
        if let Some(index) = self.active.take() {
            out.push(ChordOutput::Cancel(self.chords[index].1));
        }
        if !self.held.is_empty() {
            self.blocked = true;
        }
        out
    }

    /// Time has passed: a waiting chord that has held still for the settle time counts as pressed.
    pub fn tick(&mut self, now_ms: i64) -> Vec<ChordOutput<R>> {
        if let Some((index, deadline)) = self.pending {
            if now_ms >= deadline && self.chords[index].0.matches(&self.held) && !self.blocked {
                self.pending = None;
                self.active = Some(index);
                return vec![ChordOutput::Press(self.chords[index].1)];
            }
        }
        Vec::new()
    }
}

impl<R: Copy + PartialEq> Default for ChordTracker<R> {
    fn default() -> Self {
        ChordTracker::new()
    }
}
