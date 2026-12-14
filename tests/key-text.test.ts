// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// tests/key-text.test.ts
// Tests shortcutFromKey and displayShortcut from src/ui/key-text.ts.

import { describe, it, expect } from 'vitest';
import {
  captureKeyDown,
  captureKeyUp,
  displayShortcut,
  isChord,
  newCapture,
  OPTION_TYPING_REASON,
  oneModifierReason,
  parseModifier,
  shortcutFromKey,
  shortcutFromModifiers,
  shortcutFromSided,
  sideNote,
  whyRefused,
  type CaptureKey,
  type KeyLike,
} from '../src/ui/key-text';

// CHOICE: the it names are taken from the case's words in the block.

describe('key-text', () => {
  it('shortcutFromKey: Control and Alt with code Space gives Control+Alt+Space', () => {
    const e: KeyLike = { key: ' ', code: 'Space', ctrlKey: true, altKey: true, shiftKey: false, metaKey: false };
    expect(shortcutFromKey(e)).toBe('Control+Alt+Space');
  });

  it('shortcutFromKey: Shift and Meta with code KeyD gives Shift+Super+D', () => {
    const e: KeyLike = { key: 'd', code: 'KeyD', ctrlKey: false, altKey: false, shiftKey: true, metaKey: true };
    expect(shortcutFromKey(e)).toBe('Shift+Super+D');
  });

  it('shortcutFromKey: Code Digit1 with Control gives Control+1', () => {
    const e: KeyLike = { key: '1', code: 'Digit1', ctrlKey: true, altKey: false, shiftKey: false, metaKey: false };
    expect(shortcutFromKey(e)).toBe('Control+1');
  });

  it('shortcutFromKey: ArrowUp with Alt gives Alt+Up', () => {
    const e: KeyLike = { key: 'ArrowUp', code: 'ArrowUp', ctrlKey: false, altKey: true, shiftKey: false, metaKey: false };
    expect(shortcutFromKey(e)).toBe('Alt+Up');
  });

  it('shortcutFromKey: A modifier alone gives null', () => {
    const e: KeyLike = { key: 'Control', code: 'ControlLeft', ctrlKey: true, altKey: false, shiftKey: false, metaKey: false };
    expect(shortcutFromKey(e)).toBeNull();
  });

  it('shortcutFromKey: KeyD with no modifier gives null; F13 with none gives F13', () => {
    const d: KeyLike = { key: 'd', code: 'KeyD', ctrlKey: false, altKey: false, shiftKey: false, metaKey: false };
    const f: KeyLike = { key: 'F13', code: 'F13', ctrlKey: false, altKey: false, shiftKey: false, metaKey: false };
    expect(shortcutFromKey(d)).toBeNull();
    expect(shortcutFromKey(f)).toBe('F13');
  });

  it('displayShortcut: Control+Alt+Space on macos and windows', () => {
    expect(displayShortcut('Control+Alt+Space', 'macos')).toBe('\u2303\u2325 Space');
    expect(displayShortcut('Control+Alt+Space', 'windows')).toBe('Ctrl+Alt+Space');
  });
});

// 2026-12-13 (maintainer's test at the keyboard): refusals with reasons, and modifiers on their own.

const NO_MODS = { ctrlKey: false, altKey: false, shiftKey: false, metaKey: false };

function key(partial: Partial<CaptureKey> & { key: string; code: string }): CaptureKey {
  return { ...NO_MODS, ...partial };
}

describe('refusals say why', () => {
  it('Tab on its own: Tab is not a modifier, and what a shortcut is', () => {
    const e = key({ key: 'Tab', code: 'Tab' });
    expect(shortcutFromKey(e)).toBeNull();
    const why = whyRefused(e, 'macos');
    expect(why).toContain('Tab is not a modifier');
    expect(why).toContain('one or more modifiers (Control, Option, Shift or Command) held with one key');
    expect(why).toContain('two or more modifiers on their own');
  });

  it('a letter on its own: the same reason, in the words of Windows', () => {
    const why = whyRefused(key({ key: 'e', code: 'KeyE' }), 'windows');
    expect(why).toContain('E is not a modifier');
    expect(why).toContain('Ctrl, Alt, Shift or Win');
  });

  it('a key the form does not allow says which keys it does', () => {
    const why = whyRefused(key({ key: ';', code: 'Semicolon', ctrlKey: true }), 'linux');
    expect(why).toContain('cannot be used in a shortcut');
    expect(why).toContain('F1 to F24');
  });
});

describe('modifiers on their own', () => {
  it('two or more held together are a shortcut, one is not', () => {
    expect(shortcutFromModifiers({ ...NO_MODS, ctrlKey: true, shiftKey: true })).toBe('Control+Shift');
    expect(shortcutFromModifiers({ ...NO_MODS, altKey: true, metaKey: true, ctrlKey: true })).toBe('Control+Alt+Super');
    expect(shortcutFromModifiers({ ...NO_MODS, ctrlKey: true })).toBeNull();
    expect(shortcutFromModifiers(NO_MODS)).toBeNull();
  });

  it('isChord is true for modifiers alone only', () => {
    expect(isChord('Control+Shift')).toBe(true);
    expect(isChord('Control+Shift+T')).toBe(false);
    expect(isChord('F13')).toBe(false);
  });

  it('displayShortcut shows a chord without a key', () => {
    expect(displayShortcut('Control+Shift', 'macos')).toBe('\u2303\u21E7');
    expect(displayShortcut('Alt+Super', 'macos')).toBe('\u2325\u2318');
    expect(displayShortcut('Control+Shift', 'windows')).toBe('Ctrl+Shift');
    expect(displayShortcut('Control+Super', 'linux')).toBe('Ctrl+Super');
  });

  it('capture: left Control then left Shift, let go in any order, finishes with LeftControl+LeftShift', () => {
    const c = newCapture();
    expect(captureKeyDown(c, key({ key: 'Control', code: 'ControlLeft', ctrlKey: true }), 'macos'))
      .toEqual({ kind: 'waiting', held: 'Left \u2303' });
    expect(captureKeyDown(c, key({ key: 'Shift', code: 'ShiftLeft', ctrlKey: true, shiftKey: true }), 'macos'))
      .toEqual({ kind: 'waiting', held: 'Left \u2303 Left \u21E7' });
    // Shift comes up first: Control is still down, so the capture keeps waiting.
    expect(captureKeyUp(c, key({ key: 'Shift', code: 'ShiftLeft', ctrlKey: true }), 'macos'))
      .toEqual({ kind: 'waiting', held: 'Left \u2303' });
    expect(captureKeyUp(c, key({ key: 'Control', code: 'ControlLeft' }), 'macos'))
      .toEqual({ kind: 'done', shortcut: 'LeftControl+LeftShift' });
  });

  it('capture: one modifier let go on its own is refused with the reason', () => {
    const c = newCapture();
    captureKeyDown(c, key({ key: 'Shift', code: 'ShiftLeft', shiftKey: true }), 'macos');
    expect(captureKeyUp(c, key({ key: 'Shift', code: 'ShiftLeft' }), 'macos'))
      .toEqual({ kind: 'refused', reason: oneModifierReason('macos') });
  });

  it('capture: a key pressed with modifiers finishes at once, as before', () => {
    const c = newCapture();
    captureKeyDown(c, key({ key: 'Control', code: 'ControlLeft', ctrlKey: true }), 'macos');
    expect(captureKeyDown(c, key({ key: ' ', code: 'Space', ctrlKey: true, altKey: true }), 'macos'))
      .toEqual({ kind: 'done', shortcut: 'Control+Alt+Space' });
  });

  it('capture: Tab with no modifier is refused with the reason, Escape cancels', () => {
    const tab = captureKeyDown(newCapture(), key({ key: 'Tab', code: 'Tab' }), 'macos');
    expect(tab.kind).toBe('refused');
    expect(captureKeyDown(newCapture(), key({ key: 'Escape', code: 'Escape' }), 'macos')).toEqual({ kind: 'cancel' });
  });

  it('capture: the modifiers held at the most count, even if one is let go before the last', () => {
    const c = newCapture();
    captureKeyDown(c, key({ key: 'Control', code: 'ControlLeft', ctrlKey: true }), 'windows');
    captureKeyDown(c, key({ key: 'Alt', code: 'AltLeft', ctrlKey: true, altKey: true }), 'windows');
    captureKeyUp(c, key({ key: 'Alt', code: 'AltLeft', ctrlKey: true }), 'windows');
    // A modifier pressed again after one was let go does not widen the shortcut.
    captureKeyDown(c, key({ key: 'Shift', code: 'ShiftLeft', ctrlKey: true, shiftKey: true }), 'windows');
    expect(captureKeyUp(c, key({ key: 'Shift', code: 'ShiftLeft', ctrlKey: true }), 'windows').kind).toBe('waiting');
    expect(captureKeyUp(c, key({ key: 'Control', code: 'ControlLeft' }), 'windows'))
      .toEqual({ kind: 'done', shortcut: 'LeftControl+LeftAlt' });
  });
});

// ---- Left and right (2026-12-14, maintainer) ----

describe('left and right modifiers', () => {
  it('parseModifier reads a side, and a plain name means either side', () => {
    expect(parseModifier('LeftControl')).toEqual({ name: 'Control', side: 'Left' });
    expect(parseModifier('RightShift')).toEqual({ name: 'Shift', side: 'Right' });
    expect(parseModifier('RightSuper')).toEqual({ name: 'Super', side: 'Right' });
    expect(parseModifier('Alt')).toEqual({ name: 'Alt', side: 'Either' });
    // The arrow keys are keys, not sides.
    expect(parseModifier('Left')).toBeNull();
    expect(parseModifier('Right')).toBeNull();
    expect(parseModifier('LeftSpace')).toBeNull();
  });

  it('isChord accepts sided modifiers and still refuses a key', () => {
    expect(isChord('LeftControl+LeftShift')).toBe(true);
    expect(isChord('RightAlt+Super')).toBe(true);
    expect(isChord('LeftControl+Space')).toBe(false);
    expect(isChord('Control+Left')).toBe(false);
  });

  it('left Control and left Shift, then let go, give LeftControl+LeftShift (either order of release)', () => {
    for (const firstUp of ['Control', 'Shift']) {
      const c = newCapture();
      captureKeyDown(c, key({ key: 'Control', code: 'ControlLeft', ctrlKey: true }), 'macos');
      captureKeyDown(c, key({ key: 'Shift', code: 'ShiftLeft', ctrlKey: true, shiftKey: true }), 'macos');
      if (firstUp === 'Control') {
        captureKeyUp(c, key({ key: 'Control', code: 'ControlLeft', shiftKey: true }), 'macos');
        expect(captureKeyUp(c, key({ key: 'Shift', code: 'ShiftLeft' }), 'macos'))
          .toEqual({ kind: 'done', shortcut: 'LeftControl+LeftShift' });
      } else {
        captureKeyUp(c, key({ key: 'Shift', code: 'ShiftLeft', ctrlKey: true }), 'macos');
        expect(captureKeyUp(c, key({ key: 'Control', code: 'ControlLeft' }), 'macos'))
          .toEqual({ kind: 'done', shortcut: 'LeftControl+LeftShift' });
      }
    }
  });

  it('right-hand keys give the right-hand shortcut, and a mix of hands keeps both', () => {
    const right = newCapture();
    captureKeyDown(right, key({ key: 'Control', code: 'ControlRight', ctrlKey: true }), 'windows');
    captureKeyDown(right, key({ key: 'Shift', code: 'ShiftRight', ctrlKey: true, shiftKey: true }), 'windows');
    captureKeyUp(right, key({ key: 'Shift', code: 'ShiftRight', ctrlKey: true }), 'windows');
    expect(captureKeyUp(right, key({ key: 'Control', code: 'ControlRight' }), 'windows'))
      .toEqual({ kind: 'done', shortcut: 'RightControl+RightShift' });

    const mixed = newCapture();
    captureKeyDown(mixed, key({ key: 'Alt', code: 'AltLeft', altKey: true }), 'linux');
    captureKeyDown(mixed, key({ key: 'Meta', code: 'MetaRight', altKey: true, metaKey: true }), 'linux');
    captureKeyUp(mixed, key({ key: 'Meta', code: 'MetaRight', altKey: true }), 'linux');
    expect(captureKeyUp(mixed, key({ key: 'Alt', code: 'AltLeft' }), 'linux'))
      .toEqual({ kind: 'done', shortcut: 'LeftAlt+RightSuper' });
  });

  it('both hands of one modifier, or an event with no hand, read as either side', () => {
    const both = newCapture();
    captureKeyDown(both, key({ key: 'Control', code: 'ControlLeft', ctrlKey: true }), 'macos');
    captureKeyDown(both, key({ key: 'Control', code: 'ControlRight', ctrlKey: true }), 'macos');
    captureKeyDown(both, key({ key: 'Shift', code: 'ShiftLeft', ctrlKey: true, shiftKey: true }), 'macos');
    captureKeyUp(both, key({ key: 'Shift', code: 'ShiftLeft', ctrlKey: true }), 'macos');
    captureKeyUp(both, key({ key: 'Control', code: 'ControlLeft', ctrlKey: true }), 'macos');
    expect(captureKeyUp(both, key({ key: 'Control', code: 'ControlRight' }), 'macos'))
      .toEqual({ kind: 'done', shortcut: 'Control+LeftShift' });

    const unknown = newCapture();
    captureKeyDown(unknown, key({ key: 'Control', code: '', ctrlKey: true }), 'macos');
    captureKeyDown(unknown, key({ key: 'Shift', code: '', ctrlKey: true, shiftKey: true }), 'macos');
    captureKeyUp(unknown, key({ key: 'Shift', code: '', ctrlKey: true }), 'macos');
    expect(captureKeyUp(unknown, key({ key: 'Control', code: '' }), 'macos'))
      .toEqual({ kind: 'done', shortcut: 'Control+Shift' });
  });

  it('a key pressed with modifiers keeps no side: the system cannot tell them apart', () => {
    const c = newCapture();
    captureKeyDown(c, key({ key: 'Control', code: 'ControlLeft', ctrlKey: true }), 'macos');
    expect(captureKeyDown(c, key({ key: ' ', code: 'Space', ctrlKey: true }), 'macos'))
      .toEqual({ kind: 'done', shortcut: 'Control+Space' });
  });

  it('shortcutFromSided needs two modifiers', () => {
    expect(shortcutFromSided([{ name: 'Control', side: 'Left' }])).toBeNull();
    expect(shortcutFromSided([{ name: 'Control', side: 'Left' }, { name: 'Shift', side: 'Either' }]))
      .toBe('LeftControl+Shift');
  });

  it('displayShortcut shows the sides on macOS as "Left \u2303 Left \u21E7" and in words elsewhere', () => {
    expect(displayShortcut('LeftControl+LeftShift', 'macos')).toBe('Left \u2303 Left \u21E7');
    expect(displayShortcut('RightAlt+LeftSuper', 'macos')).toBe('Right \u2325 Left \u2318');
    expect(displayShortcut('LeftControl+Shift', 'macos')).toBe('Left \u2303 \u21E7');
    expect(displayShortcut('LeftControl+LeftShift', 'windows')).toBe('Left Ctrl+Left Shift');
    expect(displayShortcut('RightControl+RightSuper', 'linux')).toBe('Right Ctrl+Right Super');
    expect(displayShortcut('RightControl+RightSuper', 'windows')).toBe('Right Ctrl+Right Win');
  });

  it('displayShortcut shows an old chord and a shortcut with a key as before, with no sides', () => {
    expect(displayShortcut('Control+Shift', 'macos')).toBe('\u2303\u21E7');
    expect(displayShortcut('Control+Alt+Space', 'macos')).toBe('\u2303\u2325 Space');
    expect(displayShortcut('LeftControl+Space', 'macos')).toBe('\u2303 Space');
    expect(displayShortcut('F13', 'macos')).toBe('F13');
  });

  it('sideNote says "Either side" unless every modifier names its side', () => {
    expect(sideNote('Control+Alt+Space', 'macos')).toBe('Either side');
    expect(sideNote('Control+Shift', 'windows')).toBe('Either side');
    expect(sideNote('LeftControl+Space', 'macos')).toBe('Either side');
    expect(sideNote('LeftControl+LeftShift', 'macos')).toBe('');
    expect(sideNote('LeftControl+Shift', 'macos')).toBe('Either side for \u21E7');
    expect(sideNote('LeftControl+Shift', 'windows')).toBe('Either side for Shift');
    expect(sideNote('F13', 'macos')).toBe('');
  });
});

describe('Shift with a letter or a number is ordinary typing', () => {
  it('Shift+E is not a shortcut, and the reason says why', () => {
    const e = key({ key: 'E', code: 'KeyE', shiftKey: true });
    expect(shortcutFromKey(e)).toBeNull();
    const why = whyRefused(e, 'macos');
    expect(why).toContain('Shift with a letter is ordinary typing');
    expect(why).toContain('capital');
    expect(why).toContain('Control, Option or Command');
    expect(why).not.toContain('below');
    const step = captureKeyDown(newCapture(), e, 'macos');
    expect(step.kind).toBe('refused');
  });

  it('Shift+7 says a number makes a symbol', () => {
    const e = key({ key: '&', code: 'Digit7', shiftKey: true });
    expect(shortcutFromKey(e)).toBeNull();
    expect(whyRefused(e, 'windows')).toContain('Shift with a number is ordinary typing (it makes a symbol)');
    expect(whyRefused(e, 'windows')).toContain('Ctrl, Alt or Win');
  });

  it('Shift with another modifier, or with F5, is still a shortcut', () => {
    expect(shortcutFromKey(key({ key: 'E', code: 'KeyE', shiftKey: true, ctrlKey: true }))).toBe('Control+Shift+E');
    expect(shortcutFromKey(key({ key: 'F5', code: 'F5', shiftKey: true }))).toBe('Shift+F5');
  });
});

describe('Option with a letter or a number types a special character on a Mac', () => {
  const MAC_REASON = 'On a Mac, Option with a letter, number or punctuation key types a special character (\u2325E gives \u00B4). '
    + 'Add Control or Command.';

  it('Option+E is refused on a Mac with the reason, and the capture says so', () => {
    const e = key({ key: '\u00B4', code: 'KeyE', altKey: true });
    expect(OPTION_TYPING_REASON).toBe(MAC_REASON);
    expect(shortcutFromKey(e, 'macos')).toBeNull();
    expect(whyRefused(e, 'macos')).toBe(MAC_REASON);
    const step = captureKeyDown(newCapture(), e, 'macos');
    expect(step).toEqual({ kind: 'refused', reason: MAC_REASON });
  });

  it('Option+2 and Option+Shift+E are refused too, since Option+2 types a trade mark sign', () => {
    expect(shortcutFromKey(key({ key: '\u2122', code: 'Digit2', altKey: true }), 'macos')).toBeNull();
    expect(shortcutFromKey(key({ key: '\u00B4', code: 'KeyE', altKey: true, shiftKey: true }), 'macos')).toBeNull();
    expect(whyRefused(key({ key: '\u2122', code: 'Digit2', altKey: true }), 'macos')).toBe(MAC_REASON);
  });

  it('Option with Control or Command, or with Space, arrows and F keys, is still a shortcut', () => {
    expect(shortcutFromKey(key({ key: 't', code: 'KeyT', altKey: true, ctrlKey: true }), 'macos')).toBe('Control+Alt+T');
    expect(shortcutFromKey(key({ key: 'v', code: 'KeyV', altKey: true, metaKey: true }), 'macos')).toBe('Alt+Super+V');
    expect(shortcutFromKey(key({ key: ' ', code: 'Space', altKey: true }), 'macos')).toBe('Alt+Space');
    expect(shortcutFromKey(key({ key: 'ArrowUp', code: 'ArrowUp', altKey: true }), 'macos')).toBe('Alt+Up');
    expect(shortcutFromKey(key({ key: 'F5', code: 'F5', altKey: true }), 'macos')).toBe('Alt+F5');
  });

  it('Windows, Linux and a call with no system keep Alt with a letter', () => {
    const e = key({ key: 'e', code: 'KeyE', altKey: true });
    expect(shortcutFromKey(e, 'windows')).toBe('Alt+E');
    expect(shortcutFromKey(e, 'linux')).toBe('Alt+E');
    expect(shortcutFromKey(e)).toBe('Alt+E');
    expect(captureKeyDown(newCapture(), e, 'windows')).toEqual({ kind: 'done', shortcut: 'Alt+E' });
  });
});
