// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/toast/toast-fit.ts
// Keeps the paste toast's window as tall as its card: measures the card and tells the core, so nothing is clipped.

import { invoke } from '@tauri-apps/api/core';

/** Smallest change in height, in CSS pixels, worth sending to the core. */
const MIN_CHANGE = 0.5;

/**
 * Watches `card` and calls the core's `toast_fit` with its height whenever that changes.
 *
 * The card has no fixed height (its heading wraps, its preview and text box are clamped, its buttons wrap), so its
 * natural height is the height the window needs. CSS pixels are logical pixels, so the core sets the window to this
 * number as a logical size and HiDPI is handled by the system. The core clamps the number to a floor and a ceiling.
 * Returns a function that stops the watching.
 */
export function watchCardHeight(
  card: HTMLElement,
  send: (height: number) => Promise<unknown> = (height) => invoke('toast_fit', { height }),
): () => void {
  let last = -1;

  /** Measures now and sends the height if it changed. */
  const measure = (): void => {
    const height = card.getBoundingClientRect().height;
    if (height <= 0 || Math.abs(height - last) < MIN_CHANGE) return;
    last = height;
    // A failed call leaves the window as it was; the next change of size sends again.
    send(height).catch(() => {
      last = -1;
    });
  };

  const observer = new ResizeObserver(measure);
  observer.observe(card);

  // A hidden window may not run the observer, so measure again when the page becomes visible.
  const onVisible = (): void => {
    if (document.visibilityState === 'visible') {
      last = -1;
      measure();
    }
  };
  document.addEventListener('visibilitychange', onVisible);
  window.addEventListener('focus', onVisible);
  measure();

  return () => {
    observer.disconnect();
    document.removeEventListener('visibilitychange', onVisible);
    window.removeEventListener('focus', onVisible);
  };
}
