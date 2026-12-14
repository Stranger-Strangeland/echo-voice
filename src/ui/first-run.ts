// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/first-run.ts
// Builds the skippable first-run screens and finishes setup through the core.
import { clear, el } from './dom';
import { button } from './controls';
import { displayShortcut } from './key-text';
import { currentSystem } from './platform';
import { microphoneSection } from './settings-mic';
import { modelsSection } from './settings-models';
import {
  accessibilityStatus,
  finishFirstRun,
  requestAccessibility,
  saveSettings,
} from '../api/settings';
import { getTranscript } from '../api/transcripts';
import { onTranscript } from '../api/events';
import type { Effective, Settings } from '../types/settings';

function errorText(reason: unknown): string {
  return typeof reason === 'string' ? reason : 'Something went wrong. Try again.';
}

/** Render the four first-run screens, omitting the macOS permission screen elsewhere. */
export function renderFirstRun(root: HTMLElement, effective: Effective, done: () => void): void {
  let current = effective;
  let position = 0;
  let closing = false;
  let closed = false;
  let errorLine: HTMLElement | null = null;
  let transcriptBox: HTMLTextAreaElement | null = null;
  let latestText = '';
  let stopListening: (() => void) | null = null;
  const screens = currentSystem() === 'macos' ? ['microphone', 'access', 'try', 'models'] : ['microphone', 'try', 'models'];

  const showError = (message: string): void => {
    if (errorLine !== null) errorLine.textContent = message;
  };

  const save = async (settings: Settings): Promise<void> => {
    try {
      current = await saveSettings(settings);
    } catch (reason: unknown) {
      showError(errorText(reason));
    }
  };

  const close = (): void => {
    if (closing || closed) return;
    closing = true;
    void finishFirstRun().then(() => {
      closed = true;
      if (stopListening !== null) stopListening();
      done();
    }).catch((reason: unknown) => {
      closing = false;
      showError(errorText(reason));
    });
  };

  const microphoneScreen = (): HTMLElement => {
    const note = el('p', { class: 'ev-help' }, 'Allow microphone access when your system asks, then choose a microphone.');
    return el('div', {}, note, microphoneSection(current, save));
  };

  const accessScreen = (): HTMLElement => {
    const status = el('p', { class: 'ev-help', role: 'status' }, 'Checking Accessibility permission.');
    const ask = button('Ask for it', () => {
      ask.disabled = true;
      void requestAccessibility().then((granted) => {
        status.textContent = granted ? 'Accessibility permission is on.' : 'Permission is still off. You can continue and use the paste toast.';
        ask.disabled = granted;
      }).catch((reason: unknown) => {
        ask.disabled = false;
        showError(errorText(reason));
      });
    });
    void accessibilityStatus().then((granted) => {
      status.textContent = granted ? 'Accessibility permission is on.' : 'Accessibility permission is off.';
      ask.disabled = granted;
    }).catch((reason: unknown) => showError(errorText(reason)));
    return el('div', {},
      el('p', {}, 'Accessibility lets Echo Voice paste, find text fields, and learn from corrections in the field it pasted into. Only the corrected words are kept.'),
      el('p', { class: 'ev-help' }, 'Without it, every transcript goes to the paste toast.'),
      status,
      ask,
    );
  };

  const tryScreen = (): HTMLElement => {
    const shortcut = displayShortcut(current.settings.hotkeys.toggle, currentSystem());
    transcriptBox = el('textarea', {
      class: 'ev-textarea',
      'aria-label': 'Your next transcript',
      readonly: '',
      rows: '6',
      placeholder: 'Your next transcript will appear here.',
    });
    transcriptBox.value = latestText;
    return el('div', {},
      el('p', {}, `Press ${shortcut}, say a sentence, press it again.`),
      el('p', { class: 'ev-help' }, 'Whisper Large is already installed, so this works at once.'),
      transcriptBox,
    );
  };

  const modelsScreen = (): HTMLElement => el('div', {},
    el('p', {}, 'Echo Voice is ready. You can also download a more accurate or a faster model.'),
    el('p', { class: 'ev-help' }, 'Skip keeps Whisper Large.'),
    modelsSection(),
  );

  const draw = (): void => {
    clear(root);
    transcriptBox = null;
    const name = screens[position];
    const titles: Record<string, string> = {
      microphone: 'Microphone',
      access: 'Accessibility',
      try: 'Try it',
      models: 'More models (optional)',
    };
    errorLine = el('p', { class: 'ev-help', role: 'alert' });
    const body = name === 'microphone' ? microphoneScreen()
      : name === 'access' ? accessScreen()
        : name === 'try' ? tryScreen() : modelsScreen();
    const back = button('Back', () => {
      if (position > 0) {
        position -= 1;
        draw();
      }
    });
    back.disabled = position === 0;
    const next = button(position === screens.length - 1 ? 'Finish' : 'Next', () => {
      if (position === screens.length - 1) {
        close();
      } else {
        position += 1;
        draw();
      }
    }, 'primary');
    const skip = button('Skip', close);
    // CHOICE: Keep the navigation in one row so every screen has the same controls.
    const navigation = el('div', { class: 'ev-toast-buttons' }, back, skip, next);
    // 2026-12-14: the tagline, under the first screen's heading only.
    const tagline = name === 'microphone' ? [el('p', { class: 'ev-tagline' }, 'Keep your voice data nice and close.')] : [];
    root.append(el('main', { class: 'ev-first-run' }, el('h1', {}, titles[name]), ...tagline, body, errorLine, navigation));
  };

  void onTranscript((meta) => {
    void getTranscript(meta.id).then((transcript) => {
      latestText = transcript.tidyText ?? transcript.text;
      if (transcriptBox !== null) transcriptBox.value = latestText;
    }).catch((reason: unknown) => showError(errorText(reason)));
  }).then((unlisten) => {
    if (closed) unlisten();
    else stopListening = unlisten;
  }).catch((reason: unknown) => showError(errorText(reason)));

  draw();
}
