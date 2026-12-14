// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/pill/pill.ts
// The recording pill window: an Ember point, a still waveform of the microphone level, and a cancel button.

// 2026-12-14 (maintainer): the live words and the elapsed time are gone. The pill only has to
// say that a recording is going on: the Ember point on the left, a still waveform of the level, and
// an X that cancels. A note from the core (for example "One minute left.") replaces the waveform while
// it stands. The background is midnight black, and the window itself is clear, so the rounded ends show.

import './pill.css';
import { el, on } from '../ui/dom';
import { onPill } from '../api/events';
import { cancelListening } from '../api/transcripts';
import type { PillUpdate } from '../types/status';

/**
 * How many bars the waveform shows. 2026-12-14 (maintainer): the waveform stays still instead
 * of rolling from right to left ("like ants crawling"), and is half as wide: every bar shows the level
 * now, shaped by `WAVE_SHAPE`, so a new recording never shows the last one's history.
 */
export const WAVE_BARS = 11;

/** Each bar's share of the level, tallest in the middle, the same on both sides. */
export const WAVE_SHAPE: readonly number[] = [0.34, 0.5, 0.66, 0.8, 0.92, 1, 0.92, 0.8, 0.66, 0.5, 0.34];

/** A gap between level updates longer than this means a new recording: the waveform starts afresh. */
export const NEW_RECORDING_GAP_MS = 400;

/**
 * The bar heights for one level (0 to 1, already scaled): the shape times the level, each bar moved by
 * its own small wobble (0 to 1, from `wobble`) so the bars do not rise and fall as one block.
 */
export function staticBars(level: number, wobble: readonly number[]): number[] {
  const v = Math.max(0, Math.min(1, Number.isFinite(level) ? level : 0));
  return WAVE_SHAPE.map((share, i) => {
    const w = wobble[i] ?? 0.5;
    return Math.max(0, Math.min(1, v * share * (0.7 + 0.45 * w)));
  });
}

/**
 * Turns the core's level (0 at -60 dBFS, 1 at 0 dBFS) into a bar height from 0 to 1, on a fixed scale.
 * Kept for the tests and as the fallback; the pill uses `RelativeLevel`.
 */
export function barHeight(level: number): number {
  const clamped = Math.max(0, Math.min(1, Number.isFinite(level) ? level : 0));
  return Math.max(0, Math.min(1, (clamped - 0.3) / 0.55));
}

/**
 * Scales the level between the room's quiet level and the speaker's recent loudest, so normal speech
 * fills the waveform whatever the microphone's gain (2026-12-14, maintainer: "it moves if I
 * shout but not at all at normal speaking volume").
 *
 * The floor follows the quietest recent level: it drops at once and creeps up slowly. The ceiling
 * follows the loudest: it rises at once and falls back over a few seconds. The span between them is
 * never less than 0.12 (about 7 dB), so a silent room stays flat instead of magnifying hiss.
 */
export class RelativeLevel {
  private floor = 1;
  private ceiling = 0;
  private started = false;

  next(level: number): number {
    const v = Math.max(0, Math.min(1, Number.isFinite(level) ? level : 0));
    if (!this.started) {
      this.floor = v;
      this.ceiling = v + 0.12;
      this.started = true;
    }
    // At 10 updates a second: the floor rises about 0.01 a second, the ceiling falls about 0.03.
    this.floor = v < this.floor ? v : this.floor + 0.001;
    this.ceiling = v > this.ceiling ? v : this.ceiling - 0.003;
    const span = Math.max(0.12, this.ceiling - this.floor);
    return Math.max(0, Math.min(1, (v - this.floor) / span));
  }
}

/** Draws the pill once and keeps it up to date from the core's pill updates. */
export function startPill(root: HTMLElement): void {
  const bars = Array.from({ length: WAVE_BARS }, () => el('span', { class: 'ev-wave-bar' }));
  const wave = el('span', { class: 'ev-wave', 'aria-hidden': 'true' }, ...bars);
  const note = el('span', { class: 'ev-pill-note', hidden: '' });
  const cancel = el('button', {
    class: 'ev-pill-cancel', type: 'button', title: 'Cancel (Esc)', 'aria-label': 'Cancel the recording',
  }, '×');
  root.replaceChildren(
    el('div', { class: 'ev-pill', role: 'status', 'aria-label': 'Recording' },
      el('span', { class: 'ev-point', 'aria-hidden': 'true' }),
      wave, note, cancel),
  );

  let scale = new RelativeLevel();
  let lastUpdateMs = 0;
  const setBars = (heights: readonly number[], instant: boolean): void => {
    bars.forEach((bar, i) => {
      bar.style.transition = instant ? 'none' : '';
      // Silence is the pill's solid centre line (see pill.css); bars rise out of it, never as dots.
      bar.style.transform = `scaleY(${(heights[i] ?? 0).toFixed(3)})`;
    });
  };
  const draw = (update: PillUpdate): void => {
    const now = Date.now();
    const fresh = now - lastUpdateMs > NEW_RECORDING_GAP_MS;
    lastUpdateMs = now;
    if (fresh) {
      // A new recording: forget the last one's levels and start flat, with no animation from old bars.
      scale = new RelativeLevel();
      setBars(new Array<number>(WAVE_BARS).fill(0), true);
    }
    const wobble = WAVE_SHAPE.map(() => Math.random());
    setBars(staticBars(scale.next(update.level), wobble), fresh);
    const text = update.note ?? '';
    note.textContent = text;
    note.hidden = text.length === 0;
    wave.hidden = text.length > 0;
  };
  void onPill(draw);

  on(cancel, 'click', () => {
    void cancelListening();
  });
  // Esc cancels the recording too. The pill never takes focus, so this listens on the window.
  on(window, 'keydown', (e) => {
    if ((e as KeyboardEvent).key === 'Escape') {
      void cancelListening();
    }
  });
}
