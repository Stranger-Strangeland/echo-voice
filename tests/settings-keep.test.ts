// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// tests/settings-keep.test.ts
// Tests the section field lists and keys in src/ui/settings-keep.ts (the Settings page is no longer redrawn on each save).
import { describe, it, expect } from 'vitest';
import { SECTION_FIELDS, applyPatches, pickOwned, sectionKey } from '../src/ui/settings-keep';
import type { Effective, Settings } from '../src/types/settings';

function settings(): Settings {
  return {
    hotkeys: { toggle: 'Control+Alt+Space', stop: null, pasteLast: 'Control+Alt+V', typeOut: 'Control+Alt+T', holdMs: 400 } as Settings['hotkeys'], // cast: the test does not care which hotkey fields exist
    microphone: null,
    maxRecordingMinutes: 10,
    modelId: 'whisper-large-v3-turbo',
    modelLanguage: null,
    tidyOn: true,
    autoPaste: true,
    pasteMethod: 'paste',
    restoreClipboard: true,
    toastSeconds: 10,
    spelling: 'australian',
    learningOn: true,
    learningPaused: false,
    watchOtherApps: true,
    learnAfter: 2,
    retentionMinutes: 1440,
    mcpOn: false,
    mcpHttpOn: false,
    mcpDictionaryAdd: false,
    mcpTidyEdit: false,
    startAtLogin: false,
    alwaysInDock: false,
    pillPlace: 'bottom',
    firstRunDone: true,
  };
}

function effective(over: Partial<Settings> = {}, locked: string[] = []): Effective {
  return {
    settings: { ...settings(), ...over },
    locked,
    retentionChoices: [60, 1440],
    downloadAllowed: true,
    tidyAllowed: true,
  };
}

describe('settings-keep', () => {
  it('pickOwned takes only the fields the section owns', () => {
    const picked = pickOwned('learning', { ...settings(), learningOn: false, autoPaste: false });
    expect(picked).toEqual({ learningOn: false, watchOtherApps: true, learnAfter: 2 });
  });

  it('no field is owned by two sections', () => {
    const seen = new Set<string>();
    for (const fields of Object.values(SECTION_FIELDS)) {
      for (const field of fields) {
        expect(seen.has(field)).toBe(false);
        seen.add(field);
      }
    }
  });

  it('applyPatches lays patches over the settings in order', () => {
    const next = applyPatches(settings(), [{ autoPaste: false }, { autoPaste: true, toastSeconds: 5 }]);
    expect(next.autoPaste).toBe(true);
    expect(next.toastSeconds).toBe(5);
  });

  it('a section reverted to its first value still gets that value in its patch', () => {
    const first = pickOwned('output', { ...settings(), autoPaste: false });
    const back = pickOwned('output', { ...settings(), autoPaste: true });
    expect(applyPatches(settings(), [first, back]).autoPaste).toBe(true);
  });

  it('sectionKey changes when an owned field changes and not for a field of another section', () => {
    const base = sectionKey('output', effective());
    expect(sectionKey('output', effective({ spelling: 'british' }))).not.toBe(base);
    expect(sectionKey('output', effective({ learningOn: false }))).toBe(base);
  });

  it('the output section is redrawn when the model changes (its spelling note depends on it)', () => {
    expect(sectionKey('output', effective({ modelId: 'kb-whisper-large' }))).not.toBe(sectionKey('output', effective()));
  });

  it('a lock change redraws a section', () => {
    expect(sectionKey('learning', effective({}, ['learningOn']))).not.toBe(sectionKey('learning', effective()));
  });

  it('the model section looks after itself', () => {
    expect(sectionKey('model', effective({ tidyOn: false }))).toBe(sectionKey('model', effective()));
  });
});
