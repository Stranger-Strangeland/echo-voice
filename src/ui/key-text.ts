// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/key-text.ts
// Turns a key press into a shortcut written in the form the core uses, and shows a shortcut the way each system does.

/** The parts of a keyboard event that this file reads. */
export interface KeyLike {
  key: string;
  code: string;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  metaKey: boolean;
}

const NAMED_KEYS: Record<string, string> = {
  Space: 'Space',
  Enter: 'Enter',
  Tab: 'Tab',
  Backspace: 'Backspace',
  Escape: 'Escape',
  ArrowUp: 'Up',
  ArrowDown: 'Down',
  ArrowLeft: 'Left',
  ArrowRight: 'Right',
};

/** The key's name in the shortcut form, or null when the key is not one the form allows. */
function keyName(code: string): string | null {
  const letter = /^Key([A-Z])$/.exec(code);
  if (letter) return letter[1];
  const digit = /^Digit([0-9])$/.exec(code);
  if (digit) return digit[1];
  const fn = /^F([0-9]{1,2})$/.exec(code);
  if (fn) {
    const n = Number(fn[1]);
    return n >= 1 && n <= 24 ? `F${n}` : null;
  }
  return NAMED_KEYS[code] ?? null;
}

/** True for F13 to F24, the only keys that may stand without a modifier. */
function isFarFunctionKey(name: string): boolean {
  const m = /^F([0-9]{1,2})$/.exec(name);
  if (!m) return false;
  const n = Number(m[1]);
  return n >= 13 && n <= 24;
}

/**
 * Turns a key press into a shortcut such as "Control+Alt+Space".
 * Gives null for a modifier alone, an unknown key, or a key with no modifier (F13 to F24 excepted).
 */
export function shortcutFromKey(e: KeyLike, system: SystemName = 'linux'): string | null {
  const name = keyName(e.code);
  if (name === null) return null;
  const mods: string[] = [];
  if (e.ctrlKey) mods.push('Control');
  if (e.altKey) mods.push('Alt');
  if (e.shiftKey) mods.push('Shift');
  if (e.metaKey) mods.push('Super');
  if (mods.length === 0 && !isFarFunctionKey(name)) return null;
  if (isShiftTyping(e, name)) return null;
  if (isOptionTyping(e, name, system)) return null;
  return [...mods, name].join('+');
}

/** True for a letter or a number key. Shift turns these into a capital or a symbol. */
function isTypingKey(name: string): boolean {
  return /^[A-Z0-9]$/.test(name);
}

/**
 * True when Shift is the only modifier held and the key is a letter or a number: that is ordinary typing,
 * so it cannot be a shortcut. (2026-12-14, maintainer: Shift+E was taken and then lost.)
 */
function isShiftTyping(e: KeyLike, name: string): boolean {
  return e.shiftKey && !e.ctrlKey && !e.altKey && !e.metaKey && isTypingKey(name);
}

/**
 * What the core says when Option is held with a letter, number or punctuation key on a Mac and nothing makes it
 * a shortcut (OPTION_TYPING_REASON in parse.rs): those keys type a special character.
 */
export const OPTION_TYPING_REASON =
  'On a Mac, Option with a letter, number or punctuation key types a special character (\u2325E gives \u00B4). '
  + 'Add Control or Command.';

/**
 * True on a Mac when Option is held with a letter or a number and no Control or Command: Option+E types an
 * acute accent and Option+2 a trade mark sign, so it is ordinary typing (Shift too: Option+Shift+E). Other systems
 * keep Alt with a letter. Punctuation keys never reach here: keyName leaves them out of the shortcut form.
 * (2026-12-14, maintainer.)
 */
function isOptionTyping(e: KeyLike, name: string, system: SystemName): boolean {
  return system === 'macos' && e.altKey && !e.ctrlKey && !e.metaKey && isTypingKey(name);
}

const MAC_SYMBOLS: Record<string, string> = {
  Control: '⌃',
  Alt: '⌥',
  Shift: '⇧',
  Super: '⌘',
};

const WINDOWS_NAMES: Record<string, string> = {
  Control: 'Ctrl',
  Alt: 'Alt',
  Shift: 'Shift',
  Super: 'Win',
};

const LINUX_NAMES: Record<string, string> = {
  Control: 'Ctrl',
  Alt: 'Alt',
  Shift: 'Shift',
  Super: 'Super',
};

type SystemName = 'macos' | 'windows' | 'linux';

/** The four modifier names a shortcut can hold, in the order the core writes them. */
const MODIFIER_NAMES = ['Control', 'Alt', 'Shift', 'Super'] as const;

/** One of the four modifiers. */
export type ModName = (typeof MODIFIER_NAMES)[number];

/**
 * Which hand's key a modifier asks for. 2026-12-14 (maintainer): a modifier may name its side,
 * "LeftControl" or "RightShift". A plain "Control" means either hand.
 */
export type Side = 'Left' | 'Right' | 'Either';

/** A modifier of a shortcut with the side it names. */
export interface SidedModifier {
  name: ModName;
  side: Side;
}

/** Reads "Control", "LeftShift" or "RightSuper"; null for anything that is not a modifier. */
export function parseModifier(part: string): SidedModifier | null {
  const m = /^(Left|Right)?(Control|Alt|Shift|Super)$/.exec(part);
  if (!m) return null;
  return { name: m[2] as ModName, side: (m[1] as Side | undefined) ?? 'Either' };
}

/** True when the shortcut is modifiers alone, such as "Control+Shift" or "LeftControl+LeftShift" (no key). */
export function isChord(shortcut: string): boolean {
  const parts = shortcut.split('+').filter((p) => p.length > 0);
  return parts.length > 0 && parts.every((p) => parseModifier(p) !== null);
}

/** The label of a modifier on one system. */
function modifierLabel(name: ModName, system: SystemName): string {
  if (system === 'macos') return MAC_SYMBOLS[name];
  return (system === 'windows' ? WINDOWS_NAMES : LINUX_NAMES)[name];
}

/**
 * Writes modifiers (and a key, when there is one) the way the system does.
 * On macOS a modifier with a side is "Left ⌃" or "Right ⇧", written apart ("Left ⌃ Left ⇧"); with no
 * side named the symbols run together ("⌃⇧"). Elsewhere the words are joined with "+" ("Left Ctrl+Left Shift").
 * The core writes the same forms (display_shortcut in parse.rs).
 */
function formatModifiers(mods: SidedModifier[], key: string, system: SystemName): string {
  const word = (m: SidedModifier): string => (m.side === 'Either' ? '' : `${m.side} `);
  if (system === 'macos') {
    const sided = mods.some((m) => m.side !== 'Either');
    const text = sided
      ? mods.map((m) => `${word(m)}${modifierLabel(m.name, system)}`).join(' ')
      : mods.map((m) => modifierLabel(m.name, system)).join('');
    if (key === '') return text;
    return text.length > 0 ? `${text} ${key}` : key;
  }
  return [...mods.map((m) => `${word(m)}${modifierLabel(m.name, system)}`), ...(key === '' ? [] : [key])].join('+');
}

/** The modifiers of a stored shortcut, in the order given. A shortcut with a key takes either hand, so it has no sides. */
function modifiersOf(shortcut: string): { mods: SidedModifier[]; key: string } {
  const parts = shortcut.split('+').filter((p) => p.length > 0);
  const chord = isChord(shortcut);
  const key = chord ? '' : parts[parts.length - 1];
  const named = chord ? parts : parts.slice(0, -1);
  const mods: SidedModifier[] = [];
  for (const part of named) {
    const read = parseModifier(part);
    if (read !== null) mods.push(chord ? read : { name: read.name, side: 'Either' });
  }
  return { mods, key };
}

/**
 * Shows a shortcut the way the system writes it: "⌃⌥ Space" on macOS,
 * "Ctrl+Alt+Space" on Windows, and the same with "Super" on Linux.
 * Modifiers alone show with no key: "⌃⇧" on macOS, "Ctrl+Shift" elsewhere. A modifier that names its side
 * shows it: "Left ⌃ Left ⇧" on macOS, "Left Ctrl+Left Shift" elsewhere. A shortcut with a key shows no sides.
 */
export function displayShortcut(shortcut: string, system: SystemName): string {
  if (shortcut.split('+').filter((p) => p.length > 0).length === 0) return '';
  const { mods, key } = modifiersOf(shortcut);
  return formatModifiers(mods, key, system);
}

/**
 * A short note for the row, saying which hand's keys the shortcut takes: "Either side" when no modifier names
 * a side, "Either side for ⇧" when only some do, and nothing when every modifier names its side or there is none.
 */
export function sideNote(shortcut: string, system: SystemName): string {
  const { mods } = modifiersOf(shortcut);
  const open = mods.filter((m) => m.side === 'Either');
  if (mods.length === 0 || open.length === 0) return '';
  if (open.length === mods.length) return 'Either side';
  return `Either side for ${open.map((m) => modifierLabel(m.name, system)).join(system === 'macos' ? '' : ' + ')}`;
}

/** The modifiers of a keyboard event or capture, held down together. */
export interface ModifierState {
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  metaKey: boolean;
}

/**
 * Turns modifiers held with no key into a shortcut such as "Control+Shift" (either hand).
 * Gives null for fewer than two: one modifier on its own is not a shortcut.
 */
export function shortcutFromModifiers(m: ModifierState): string | null {
  const mods: string[] = [];
  if (m.ctrlKey) mods.push('Control');
  if (m.altKey) mods.push('Alt');
  if (m.shiftKey) mods.push('Shift');
  if (m.metaKey) mods.push('Super');
  return mods.length >= 2 ? mods.join('+') : null;
}

/** Writes sided modifiers as a shortcut: [Left Control, Left Shift] gives "LeftControl+LeftShift"; null for fewer than two. */
export function shortcutFromSided(mods: SidedModifier[]): string | null {
  if (mods.length < 2) return null;
  return mods.map((m) => (m.side === 'Either' ? m.name : `${m.side}${m.name}`)).join('+');
}

/** The modifier names the way each system words them, for sentences. */
function modifierWords(system: 'macos' | 'windows' | 'linux'): string {
  if (system === 'macos') return 'Control, Option, Shift or Command';
  if (system === 'windows') return 'Ctrl, Alt, Shift or Win';
  return 'Ctrl, Alt, Shift or Super';
}

/** The modifiers that can go with Shift to make a shortcut, as the system words them. */
function shiftPartners(system: SystemName): string {
  if (system === 'macos') return 'Control, Option or Command';
  if (system === 'windows') return 'Ctrl, Alt or Win';
  return 'Ctrl, Alt or Super';
}

/** The sentence for one modifier held on its own and let go. */
export function oneModifierReason(system: 'macos' | 'windows' | 'linux'): string {
  return `One modifier on its own cannot be a shortcut. Hold two or more together (${modifierWords(system)}), or add a key.`;
}

/** The key's label for a sentence: "Tab", "E", "F5". */
function keyLabel(e: KeyLike): string {
  return keyName(e.code) ?? (e.key.length === 1 ? e.key.toUpperCase() : e.key);
}

/**
 * Says why a key press cannot be a shortcut, in a sentence for the person.
 * Used when shortcutFromKey gives null: a key with no modifier (Tab, E), or a key the form does not allow.
 */
export function whyRefused(e: KeyLike, system: 'macos' | 'windows' | 'linux'): string {
  const name = keyName(e.code);
  if (name === null) {
    return `${keyLabel(e)} cannot be used in a shortcut. Use a letter, a number, F1 to F24, Space, Enter, Tab, Backspace or an arrow key, with a modifier.`;
  }
  if (isOptionTyping(e, name, system)) return OPTION_TYPING_REASON;
  if (isShiftTyping(e, name)) {
    const [what, makes] = /^[0-9]$/.test(name) ? ['a number', 'a symbol'] : ['a letter', 'a capital'];
    // The core words it the same way (shift_typing_reason in parse.rs).
    return `Shift with ${what} is ordinary typing (it makes ${makes}), so it cannot be a shortcut. `
      + `Add ${shiftPartners(system)} as well, or choose another key.`;
  }
  return `${keyLabel(e)} is not a modifier. A shortcut is one or more modifiers (${modifierWords(system)}) held with one key, or two or more modifiers on their own.`;
}

/** Keys that count as a modifier in a shortcut. The others in a keyboard event's list (Caps Lock, Fn) are ignored. */
const SHORTCUT_MODIFIERS = new Set(['Shift', 'Control', 'Alt', 'Meta', 'OS', 'Super']);

/** What a capture does after a key goes down or up. */
export type CaptureStep =
  | { kind: 'waiting'; held: string }
  | { kind: 'done'; shortcut: string }
  | { kind: 'refused'; reason: string }
  | { kind: 'cancel' }
  | { kind: 'ignore' };

/** Which of one modifier's two keys are down. */
interface Hands {
  left: boolean;
  right: boolean;
}

/**
 * What a capture remembers between key presses: which modifier keys are down, the most modifiers held together
 * (each with the hand it was pressed with), and whether one has been let go.
 */
export interface CaptureState {
  down: Record<ModName, Hands>;
  peak: SidedModifier[];
  released: boolean;
}

/** A capture that has seen nothing yet. */
export function newCapture(): CaptureState {
  return {
    down: {
      Control: { left: false, right: false },
      Alt: { left: false, right: false },
      Shift: { left: false, right: false },
      Super: { left: false, right: false },
    },
    peak: [],
    released: false,
  };
}

/** The key event parts a capture reads. */
export type CaptureKey = KeyLike & { repeat?: boolean };

/**
 * The modifier key an event's `code` names, and its hand: "ShiftLeft", "ControlRight", "AltLeft", "MetaRight".
 * (Some browsers write the system key as "OSLeft" and "OSRight".) Null when the code names neither hand.
 */
function modifierKey(code: string): { name: ModName; hand: 'left' | 'right' } | null {
  const m = /^(Control|Alt|Shift|Meta|OS)(Left|Right)$/.exec(code);
  if (!m) return null;
  return { name: m[1] === 'Meta' || m[1] === 'OS' ? 'Super' : (m[1] as ModName), hand: m[2] === 'Left' ? 'left' : 'right' };
}

/** Which modifiers an event says are held, from its flags. */
function flagged(e: ModifierState): Record<ModName, boolean> {
  return { Control: e.ctrlKey, Alt: e.altKey, Shift: e.shiftKey, Super: e.metaKey };
}

/** Notes the modifier key an event moved, and forgets any key the event's flags say is no longer down. */
function track(state: CaptureState, e: CaptureKey, isDown: boolean): void {
  const moved = modifierKey(e.code);
  if (moved !== null) state.down[moved.name][moved.hand] = isDown;
  const held = flagged(e);
  for (const name of MODIFIER_NAMES) {
    if (!held[name]) state.down[name] = { left: false, right: false };
  }
}

/** The modifiers held now, each with its hand: both hands, or a hand the events never named, read as either. */
function heldNow(state: CaptureState, e: ModifierState): SidedModifier[] {
  const held = flagged(e);
  const out: SidedModifier[] = [];
  for (const name of MODIFIER_NAMES) {
    if (!held[name]) continue;
    const { left, right } = state.down[name];
    out.push({ name, side: left && !right ? 'Left' : right && !left ? 'Right' : 'Either' });
  }
  return out;
}

/**
 * A key went down while the person is choosing a shortcut. A modifier keeps the capture waiting and shows what is
 * held; any other key finishes it with that key and the modifiers held (either hand, as the system cannot tell
 * them apart for a shortcut with a key), or says why it cannot be used. A bare Escape cancels.
 */
export function captureKeyDown(state: CaptureState, e: CaptureKey, system: SystemName): CaptureStep {
  if (SHORTCUT_MODIFIERS.has(e.key)) {
    track(state, e, true);
    if (!state.released) state.peak = heldNow(state, e);
    return { kind: 'waiting', held: heldText(state.peak, system) };
  }
  if (e.repeat === true) return { kind: 'ignore' };
  if (e.key === 'Escape' && !e.shiftKey && !e.ctrlKey && !e.altKey && !e.metaKey) return { kind: 'cancel' };
  if (e.key === 'CapsLock' || e.key === 'Fn' || e.key === 'AltGraph' || e.key === 'Hyper') return { kind: 'ignore' };
  const shortcut = shortcutFromKey(e, system);
  if (shortcut === null) return { kind: 'refused', reason: whyRefused(e, system) };
  return { kind: 'done', shortcut };
}

/**
 * A key went up. When it was a modifier and every modifier is now up, and a key was never pressed, the modifiers
 * held together at the most are the shortcut (two or more, each with its hand: "LeftControl+LeftShift"), or are
 * refused (one).
 */
export function captureKeyUp(state: CaptureState, e: CaptureKey, system: SystemName): CaptureStep {
  if (!SHORTCUT_MODIFIERS.has(e.key)) return { kind: 'ignore' };
  state.released = true;
  track(state, e, false);
  if (e.ctrlKey || e.altKey || e.shiftKey || e.metaKey) {
    return { kind: 'waiting', held: heldText(heldNow(state, e), system) };
  }
  const shortcut = shortcutFromSided(state.peak);
  if (shortcut !== null) return { kind: 'done', shortcut };
  return state.peak.length > 0 ? { kind: 'refused', reason: oneModifierReason(system) } : { kind: 'ignore' };
}

/** The modifiers held, written the way the system writes them: "Left ⌃ Left ⇧" on macOS, "Left Ctrl + Left Shift" elsewhere. */
function heldText(mods: SidedModifier[], system: SystemName): string {
  if (system === 'macos') return formatModifiers(mods, '', system);
  return formatModifiers(mods, '', system).split('+').join(' + ');
}
