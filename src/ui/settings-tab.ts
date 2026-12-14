// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/settings-tab.ts
// Builds the Settings tab and saves changes through the Rust core.
//
// 2026-12-13 (maintainer's test on macOS 26: ticking a box showed a spinning wheel, redrew every
// section and jumped back to the top). A save no longer redraws the page:
//  - the control shows the new value at once (it is the browser's own checkbox, select or slider);
//  - each section's save sends only the fields that section owns (settings-keep.ts), laid over the
//    newest settings the core has confirmed, and saves go one after another, in order;
//  - when the core's settings event asks the app to draw this tab again (app.ts does that after every
//    change, having cleared the panel), the sections already on the page are put back as they were, and
//    only a section whose own values differ is rebuilt. Scroll position and keyboard focus are kept;
//  - if a save fails, that section alone is rebuilt from the confirmed settings and says why.
import './settings-extra.css';
import { clear, el } from './dom';
import { hotkeysSection } from './settings-hotkeys';
import { microphoneSection } from './settings-mic';
import { modelsSection } from './settings-models';
import { outputSection } from './settings-output';
import { learningSection } from './settings-learning';
import { storageSection } from './settings-storage';
import { mcpSection } from './settings-mcp';
import { generalSection } from './settings-general';
import { aboutSection } from './settings-about';
import { applyPatches, pickOwned, sectionKey } from './settings-keep';
import type { Patch } from './settings-keep';
import { saveSettings } from '../api/settings';
import type { Effective, Settings } from '../types/settings';

type Save = (settings: Settings) => Promise<void>;
type SectionBuilder = (effective: Effective, save: Save) => HTMLElement;

/** One section on the page: its wrapper, what it drew, its error line and the key of what it shows. */
interface Part {
  id: string;
  build: SectionBuilder;
  wrapper: HTMLElement;
  content: HTMLElement;
  errorLine: HTMLElement;
  key: string;
}

/** A save that has been asked for and has not come back yet. */
interface Pending {
  id: string;
  patch: Patch;
}

const SECTIONS: readonly (readonly [string, SectionBuilder])[] = [
  ['hotkeys', hotkeysSection],
  ['microphone', microphoneSection],
  ['model', modelsSection],
  ['output', outputSection],
  ['learning', learningSection],
  ['storage', storageSection],
  ['mcp', (current) => mcpSection(current)],
  ['general', generalSection],
  ['about', () => aboutSection()],
];

let host: HTMLElement | null = null;
let parts: Part[] = [];
/** The newest settings the core has told us about. */
let confirmed: Effective | null = null;
let pending: Pending[] = [];
let chain: Promise<void> = Promise.resolve();
/** True when something other than this tab has been drawn into the panel since this tab last was. */
let foreign = false;
let lastScroll = 0;
let lastFocus: HTMLElement | null = null;
let observer: MutationObserver | null = null;
const watched = new WeakSet<HTMLElement>();

function errorText(error: unknown): string {
  return typeof error === 'string' ? error : 'Settings were not saved. Try again.';
}

/** The confirmed settings with every save still on its way laid over them, as the page shows them. */
function withPending(effective: Effective): Effective {
  if (pending.length === 0) return effective;
  return { ...effective, settings: applyPatches(effective.settings, pending.map((p) => p.patch)) };
}

function makePart(id: string, build: SectionBuilder, effective: Effective): Part {
  const errorLine = el('p', {
    class: 'ev-notice ev-notice-problem',
    role: 'alert',
    'aria-live': 'polite',
  });
  const part: Part = {
    id,
    build,
    wrapper: el('div', { id }),
    content: el('div'),
    errorLine,
    key: sectionKey(id, effective),
  };
  part.content = build(effective, (settings) => enqueue(id, settings));
  part.wrapper.append(part.content, errorLine);
  return part;
}

/** Draws one section again in place, from these settings. */
function rebuildPart(part: Part, effective: Effective): void {
  const next = part.build(effective, (settings) => enqueue(part.id, settings));
  part.content.replaceWith(next);
  part.content = next;
  part.key = sectionKey(part.id, effective);
}

/** Notes anything drawn into the panel that is not one of this tab's sections. */
function noteRecords(records: MutationRecord[]): void {
  for (const record of records) {
    for (const node of Array.from(record.addedNodes)) {
      if (!parts.some((part) => part.wrapper === node)) foreign = true;
    }
  }
}

function watch(root: HTMLElement): void {
  if (watched.has(root)) return;
  watched.add(root);
  if (typeof MutationObserver !== 'undefined') {
    observer = new MutationObserver((records) => noteRecords(records));
    observer.observe(root, { childList: true });
  }
  root.addEventListener(
    'scroll',
    () => {
      // An emptied panel reads 0; only a panel with content tells where the person was.
      if (root.firstChild !== null) lastScroll = root.scrollTop;
    },
    { passive: true },
  );
  root.addEventListener('focusin', (event) => {
    if (event.target instanceof HTMLElement) lastFocus = event.target;
  });
  root.addEventListener('focusout', () => {
    // Taking a control out of the page also blurs it; only a move to somewhere else forgets it.
    setTimeout(() => {
      if (lastFocus !== null && lastFocus.isConnected && document.activeElement !== lastFocus) {
        lastFocus = null;
      }
    }, 0);
  });
}

function fullBuild(root: HTMLElement, effective: Effective): void {
  host = root;
  parts = SECTIONS.map(([id, build]) => makePart(id, build, effective));
  clear(root);
  for (const part of parts) root.append(part.wrapper);
  watch(root);
}

/** Puts the sections back into a panel that was cleared, with the scroll position and focus they had. */
function putBack(root: HTMLElement): void {
  clear(root);
  for (const part of parts) root.append(part.wrapper);
  root.scrollTop = lastScroll;
  if (lastFocus !== null && root.contains(lastFocus) && document.activeElement !== lastFocus) {
    lastFocus.focus({ preventScroll: true });
  }
}

/**
 * Asks for a save of what section `id` owns. The core saves one change at a time, in the order asked.
 * The returned promise always settles without an error: a failure is shown in the section's error line.
 */
function enqueue(id: string, settings: Settings): Promise<void> {
  const item: Pending = { id, patch: pickOwned(id, settings) };
  pending.push(item);
  const part = parts.find((p) => p.id === id);
  if (part !== undefined) {
    part.errorLine.textContent = '';
    if (confirmed !== null) part.key = sectionKey(id, withPending(confirmed));
  }
  const job = chain.then(() => run(item));
  chain = job;
  return job;
}

async function run(item: Pending): Promise<void> {
  let failure: string | null = null;
  try {
    if (confirmed === null) throw new Error('not ready');
    const merged: Settings = { ...confirmed.settings, ...item.patch };
    confirmed = await saveSettings(merged);
  } catch (error: unknown) {
    failure = errorText(error);
  }
  pending = pending.filter((p) => p !== item);
  const part = parts.find((p) => p.id === item.id);
  if (confirmed === null) return;
  if (failure !== null) {
    // Roll the section back to what the core really holds, and say why.
    if (part !== undefined) {
      rebuildPart(part, withPending(confirmed));
      part.errorLine.textContent = failure;
    }
    return;
  }
  if (pending.length === 0) reconcile(confirmed);
}

/** After the last save is back: rebuild only a section that does not show what the core now holds (a value held to its range, for example). */
function reconcile(effective: Effective): void {
  for (const part of parts) {
    if (sectionKey(part.id, effective) !== part.key) rebuildPart(part, effective);
  }
}

/**
 * Renders every Settings section. When the panel is drawn again straight after the core reports a change,
 * the sections already built are put back and only a section whose own values changed is built again.
 * `open` scrolls to one section; nothing passes it after a save.
 */
export function renderSettings(
  root: HTMLElement,
  effective: Effective,
  open: string | null,
): void {
  if (observer !== null && host === root) noteRecords(observer.takeRecords());
  confirmed = effective;
  const shown = withPending(effective);
  if (host === root && parts.length > 0 && !foreign) {
    for (const part of parts) {
      if (sectionKey(part.id, shown) !== part.key) rebuildPart(part, shown);
    }
    if (!parts.every((part) => part.wrapper.parentNode === root)) putBack(root);
  } else {
    fullBuild(root, shown);
  }
  foreign = false;
  observer?.takeRecords();

  if (open !== null) {
    // CHOICE: Section ids are their lower-case names, matching tab links.
    const target = root.querySelector<HTMLElement>(`#${open.toLowerCase()}`);
    target?.scrollIntoView({ block: 'start' });
  }
}
