// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/tidy-tab.ts
// The Tidy tab of the main window: the on/off switch, a Try it box, and the table of tidy rules with an inline editor.
// Added 2026-12-14. The rules and their checks live in the Rust core (src-tauri/src/tidy/); this file shows them.
//
// Redraws: the tab is built once when it is opened. After that nothing redraws it. A change from anywhere
// (the window, or a connected app over MCP) arrives as the `tidy-rules` event, or as the answer to a save,
// and the rows are patched in place by rule id (tidy-rows.ts plans it). An open editor, the scroll position
// and the focus stay where they were, and nothing spins. The settings event reaches the tab through
// `updateTidySettings`, which only changes the switch.

import './model-table.css';
import './tidy.css';
import { el, clear, on } from './dom';
import { button, section, toggleRow, confirmAction } from './controls';
import { isLocked } from './lock';
import { getSettings, saveSettings } from '../api/settings';
import { deleteTidyRule, exportTidyRules, getTidyRules, importTidyRules, moveTidyRule, previewTidy, resetTidyRules, saveTidyRule } from '../api/tidy';
import { rulesInFile } from './tidy-text';
import { onTidyRules } from '../api/events';
import { pickOwned } from './settings-keep';
import {
  ADDABLE_KINDS, LAYOUT_ACTIONS, blankRule, fieldsFor, findLabel, firedSummary, kindHelp, kindLabel, ruleName, sourceLabel,
  usesAction,
} from './tidy-text';
import {
  STARTING_RULE_NOTE, canDelete, contentKey, countLine, debounce, failureText, findCell, hasOptions,
  moveTarget, optionsOn, planRows, reorderSteps, replaceCell, ruleToSave, rowSignature,
} from './tidy-rows';
import type { EditFields } from './tidy-rows';
import type { Effective, Settings } from '../types/settings';
import type { TidyKind, TidyResult, TidyRule } from '../types/tidy';

/** How long typing must pause before the Try it box asks the core to tidy the text. */
const PREVIEW_DELAY_MS = 250;

/** The words shown above the Try it box. */
const EXPLANATION =
  'Tidy runs these rules, top to bottom, on every transcript. It runs on this computer and sends nothing anywhere. '
  + 'Your original words are always kept.';

/** The words in the Try it result box while there is nothing to show. */
const TRY_EMPTY = 'The tidied text appears here.';

/** One rule's row on the page, with the parts that are updated in place. */
interface Row {
  id: string;
  rule: TidyRule;
  tr: HTMLTableRowElement;
  editorTr: HTMLTableRowElement | null;
  editor: Editor | null;
  sig: string;
  parts: {
    enabled: HTMLInputElement;
    up: HTMLButtonElement;
    down: HTMLButtonElement;
    kind: HTMLElement;
    find: HTMLElement;
    replace: HTMLElement;
    options: HTMLElement;
    hits: HTMLElement;
    madeBy: HTMLElement;
    note: HTMLElement;
    edit: HTMLButtonElement;
    del: HTMLButtonElement;
    delWrap: HTMLElement;
  };
}

/** An open editor: its element, how to focus it, and how to tell it the rule changed elsewhere. */
interface Editor {
  root: HTMLElement;
  focus(): void;
  /** Tells the editor the rule's text changed somewhere else, so it can say so. */
  changedElsewhere(): void;
}

/** What the tab holds while it is on the screen. */
interface Instance {
  root: HTMLElement;
  disposed: boolean;
  confirmed: Effective;
  rules: TidyRule[];
  rows: Map<string, Row>;
  tbody: HTMLTableSectionElement;
  count: HTMLElement;
  message: HTMLElement;
  newHost: HTMLElement;
  newEditor: Editor | null;
  switchHost: HTMLElement;
  offNote: HTMLElement;
  switchSaves: number;
  chain: Promise<void>;
  tryInput: HTMLTextAreaElement;
  tryResult: HTMLElement;
  tryLine: HTMLElement;
  previewSeq: number;
  preview: ReturnType<typeof debounce<[]>>;
  lastResult: TidyResult | null;
  off: (() => void) | null;
}

let current: Instance | null = null;

/** Takes the tab down: its listener, its waiting preview and its state. Called when another tab is opened. */
export function disposeTidy(): void {
  if (current === null) return;
  current.disposed = true;
  current.preview.cancel();
  current.off?.();
  current = null;
}

/** Tells the open tab the settings changed: the switch follows, and nothing else is redrawn. */
export function updateTidySettings(effective: Effective): void {
  const tab = current;
  if (tab === null) return;
  tab.confirmed = effective;
  if (tab.switchSaves === 0) drawSwitch(tab);
}

/** Draws the Tidy tab into `root`. The panel has just been cleared by the caller. */
export function renderTidy(root: HTMLElement, effective: Effective): void {
  disposeTidy();
  clear(root);

  const message = el('p', { class: 'td-message', role: 'status', 'aria-live': 'polite' });
  const switchHost = el('div');
  const offNote = el(
    'p',
    { class: 'ev-help' },
    'Tidy is switched off, so transcripts are not tidied. You can still change the rules and try them below.',
  );
  const tryInput = el('textarea', {
    class: 'ev-textarea',
    rows: '3',
    'aria-label': 'Text to tidy',
    placeholder: 'Type or paste some text here, such as: so um I think that that is fine',
  });
  const tryResult = el('div', { class: 'td-result', 'aria-label': 'Tidied text', 'aria-live': 'polite' });
  tryResult.dataset.empty = TRY_EMPTY;
  const tryLine = el('p', { class: 'td-fired' });
  const count = el('span', { class: 'ev-help' });
  const newHost = el('div');
  const tbody = el('tbody');

  const tab: Instance = {
    root,
    disposed: false,
    confirmed: effective,
    rules: [],
    rows: new Map(),
    tbody,
    count,
    message,
    newHost,
    newEditor: null,
    switchHost,
    offNote,
    switchSaves: 0,
    chain: Promise.resolve(),
    tryInput,
    tryResult,
    tryLine,
    previewSeq: 0,
    preview: debounce(() => void runPreview(tab), PREVIEW_DELAY_MS),
    lastResult: null,
    off: null,
  };
  current = tab;

  on(tryInput, 'input', () => tab.preview.call());

  const addButton = button('Add rule', () => openNewEditor(tab));
  const resetButton = button('Reset to starting rules', () => {
    void (async () => {
      const yes = await confirmAction(
        'Put the starting rules back as they came, switched on and in their first order? Your own rules are kept, after them.',
        'Reset',
      );
      if (!yes || tab.disposed) return;
      say(tab, '');
      try {
        setRules(tab, await resetTidyRules());
        say(tab, 'The starting rules are back as they came.', 'ok');
      } catch (error: unknown) {
        say(tab, failureText(error, 'The rules were not reset. Try again.'), 'problem');
      }
    })();
  });
  resetButton.title = 'The starting rules go back to how they came. Your own rules are kept, after them.';

  // 2026-12-14 (maintainer): import and export, to share rules between installs.
  const fileInput = el('input', { type: 'file', accept: '.json,application/json', hidden: '', 'aria-label': 'Import a tidy rules file' });
  on(fileInput, 'change', () => {
    const file = fileInput.files?.[0];
    fileInput.value = '';
    if (!file) return;
    void (async () => {
      try {
        const text = await file.text();
        const incoming = rulesInFile(text);
        const mine = tab.rules.length;
        const question = incoming === null
          ? `Replace your ${mine} rules with the rules in ${file.name}? A copy of your current rules is kept as tidy-rules.json.before-import.`
          : `Replace your ${mine} rules with the ${incoming} rules in ${file.name}? A copy of your current rules is kept as tidy-rules.json.before-import.`;
        const yes = await confirmAction(question, 'Replace my rules');
        if (!yes || tab.disposed) return;
        say(tab, '');
        setRules(tab, await importTidyRules(text));
        say(tab, `Imported the rules from ${file.name}. Your old rules are kept as tidy-rules.json.before-import.`, 'ok');
      } catch (error: unknown) {
        say(tab, failureText(error, 'The rules were not imported. Nothing was changed.'), 'problem');
      }
    })();
  });
  const importButton = button('Import', () => fileInput.click());
  importButton.title = 'Replace these rules with a file exported from Echo Voice. You are asked first.';
  const exportButton = button('Export', () => {
    void (async () => {
      try {
        const text = await exportTidyRules();
        const url = URL.createObjectURL(new Blob([text], { type: 'application/json' }));
        const link = el('a', { href: url, download: 'echo-voice-tidy-rules.json' });
        document.body.append(link);
        link.click();
        link.remove();
        URL.revokeObjectURL(url);
        say(tab, 'Exported echo-voice-tidy-rules.json.', 'ok');
      } catch (error: unknown) {
        say(tab, failureText(error, 'The rules were not exported. Try again.'), 'problem');
      }
    })();
  });
  exportButton.title = 'Save these rules as a file, to import on another computer.';

  const headings = ['On', 'Order', 'Kind', 'Find', 'Replace with', 'Options', 'Times used', 'Made by', 'Note', 'Edit or delete'];
  const head = el('tr', {}, ...headings.map((name) => el('th', { scope: 'col' }, name)));
  const table = el('table', { class: 'mt-table td-table' },
    el('caption', { class: 'mt-caption' }, 'Tidy rules, in the order they run'),
    el('thead', {}, head),
    tbody,
  );
  const wrap = el('div', { class: 'mt-wrap td-wrap', role: 'region', 'aria-label': 'Tidy rules', tabindex: '0' }, table);

  root.append(
    el('div', { class: 'td-root' },
      el('div', { class: 'ev-button-bank', role: 'group', 'aria-label': 'Tidy rules list' },
        addButton, importButton, exportButton, resetButton, fileInput),
      section(
        'Tidy',
        switchHost,
        offNote,
        el('p', { class: 'ev-help' }, EXPLANATION),
      ),
      section(
        'Try it',
        el('div', { class: 'td-try' },
          tryInput,
          tryResult,
          tryLine,
          el('p', { class: 'ev-help' }, 'This only shows what the rules would do. Nothing is saved or counted.'),
        ),
      ),
      section(
        'Rules',
        el('div', { class: 'td-bar' }, count),
        newHost,
        message,
        wrap,
      ),
    ),
  );

  drawSwitch(tab);
  drawCount(tab);

  // Listen first, then read the table, so a change between the two is not missed.
  void onTidyRules((rules) => {
    if (!tab.disposed) setRules(tab, rules);
  }).then((unlisten) => {
    if (tab.disposed) unlisten();
    else tab.off = unlisten;
  });
  void getTidyRules()
    .then((rules) => {
      // An event that already arrived is newer than this read; keep the newer table.
      if (!tab.disposed && tab.rules.length === 0) setRules(tab, rules);
    })
    .catch((error: unknown) => say(tab, failureText(error, 'The rules could not be read. Try again.'), 'problem'));
}

// ---- The switch ----

/** Draws the "Tidy my transcripts" switch from the confirmed settings (and the lock note when policy locks it). */
function drawSwitch(tab: Instance): void {
  const settings = tab.confirmed.settings;
  const row = toggleRow('Tidy my transcripts', settings.tidyOn, isLocked(tab.confirmed, 'tidyOn'), (value) => {
    saveTidyOn(tab, row, value);
  });
  const old = tab.switchHost.firstElementChild;
  if (old !== null) {
    // Keep the box the person is using when only its value differs: set it, do not rebuild.
    const oldBox = old.querySelector('input');
    const newBox = row.querySelector('input');
    const sameLock = oldBox !== null && newBox !== null && oldBox.disabled === newBox.disabled;
    if (sameLock && oldBox !== null) {
      oldBox.checked = settings.tidyOn;
      tab.offNote.hidden = settings.tidyOn;
      return;
    }
    old.replaceWith(row);
  } else {
    tab.switchHost.append(row);
  }
  tab.offNote.hidden = settings.tidyOn;
}

/** Saves the switch alone, after any save already on its way; a failure puts the box back and says why. */
function saveTidyOn(tab: Instance, row: HTMLElement, value: boolean): void {
  tab.switchSaves += 1;
  tab.offNote.hidden = value;
  tab.chain = tab.chain.then(async () => {
    try {
      // Newest settings first, so a change made in the Settings tab is not undone.
      const latest = (await getSettings()).settings;
      const wanted: Settings = { ...latest, tidyOn: value };
      const merged: Settings = { ...latest, ...pickOwned('tidy', wanted) };
      tab.confirmed = await saveSettings(merged);
      say(tab, '');
    } catch (error: unknown) {
      say(tab, failureText(error, 'The switch was not saved. Try again.'), 'problem');
      const box = row.querySelector('input');
      if (box !== null) box.checked = tab.confirmed.settings.tidyOn;
    }
    tab.switchSaves -= 1;
    if (!tab.disposed && tab.switchSaves === 0) drawSwitch(tab);
  });
}

// ---- Messages ----

/** Shows a line under the Rules heading: a problem in the alert style, a confirmation in plain help text. */
function say(tab: Instance, text: string, kind: 'ok' | 'problem' = 'ok'): void {
  tab.message.className = text === '' ? 'td-message' : kind === 'problem' ? 'td-message ev-notice ev-notice-problem' : 'td-message ev-help';
  tab.message.setAttribute('role', kind === 'problem' ? 'alert' : 'status');
  tab.message.textContent = text;
}

function drawCount(tab: Instance): void {
  tab.count.textContent = countLine(tab.rules.length);
}

// ---- Try it ----

/** Asks the core to tidy the box's text and shows the answer. A late answer to an older text is dropped. */
async function runPreview(tab: Instance): Promise<void> {
  const text = tab.tryInput.value;
  const seq = ++tab.previewSeq;
  if (text.trim() === '') {
    tab.lastResult = null;
    tab.tryResult.textContent = '';
    tab.tryResult.dataset.empty = TRY_EMPTY;
    tab.tryLine.textContent = '';
    return;
  }
  try {
    const result = await previewTidy(text);
    if (tab.disposed || seq !== tab.previewSeq) return;
    showPreview(tab, result);
  } catch (error: unknown) {
    if (tab.disposed || seq !== tab.previewSeq) return;
    tab.tryResult.textContent = '';
    tab.tryLine.textContent = failureText(error, 'The text could not be tidied. Try again.');
  }
}

function showPreview(tab: Instance, result: TidyResult): void {
  tab.lastResult = result;
  tab.tryResult.textContent = result.text;
  // A result with nothing left says so, in place of the waiting words.
  tab.tryResult.dataset.empty = result.text === '' ? 'Nothing is left.' : TRY_EMPTY;
  tab.tryLine.textContent = firedSummary(result, tab.rules);
}

// ---- The table ----

/** Patches the rows into the new table by rule id: adds, removes and changes only what differs, and keeps the order. */
function setRules(tab: Instance, rules: readonly TidyRule[]): void {
  if (tab.disposed) return;
  const next = [...rules];
  const shown = new Map<string, string>();
  for (const [id, row] of tab.rows) shown.set(id, row.sig);
  const plan = planRows(shown, next);
  const active = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  tab.rules = next;

  for (const id of plan.remove) {
    const row = tab.rows.get(id);
    if (row === undefined) continue;
    if (row.editor !== null) say(tab, 'A rule you were editing was removed somewhere else.', 'problem');
    row.tr.remove();
    row.editorTr?.remove();
    tab.rows.delete(id);
  }
  for (const rule of next) {
    const row = tab.rows.get(rule.id);
    if (row === undefined) {
      const made = makeRow(tab, rule);
      tab.rows.set(rule.id, made);
      tab.tbody.append(made.tr);
    } else if (plan.change.includes(rule.id)) {
      const textChanged = contentKey(row.rule) !== contentKey(rule);
      updateRow(row, rule);
      if (textChanged && row.editor !== null) row.editor.changedElsewhere();
    }
  }

  const onPage = [...tab.tbody.querySelectorAll<HTMLTableRowElement>(':scope > tr[data-rule-id]')].map(
    (tr) => tr.dataset.ruleId ?? '',
  );
  for (const step of reorderSteps(onPage, plan.order)) {
    const row = tab.rows.get(step.id);
    if (row === undefined) continue;
    const before = step.before === null ? null : (tab.rows.get(step.before)?.tr ?? null);
    tab.tbody.insertBefore(row.tr, before);
    if (row.editorTr !== null) row.tr.after(row.editorTr);
  }
  next.forEach((rule, index) => {
    const row = tab.rows.get(rule.id);
    if (row === undefined) return;
    row.parts.up.disabled = moveTarget(next, rule.id, 'up') === null;
    row.parts.down.disabled = moveTarget(next, rule.id, 'down') === null;
    row.tr.classList.toggle('td-first', index === 0);
  });

  // A row that was moved lost the focus: give it back, or to the other order button when this one is now disabled.
  if (active !== null && active.isConnected && document.activeElement !== active && !(active as HTMLButtonElement).disabled) {
    active.focus({ preventScroll: true });
  } else if (active instanceof HTMLButtonElement && active.disabled) {
    const row = active.closest('tr');
    const other = row?.querySelector<HTMLButtonElement>('.td-step:not(:disabled)');
    other?.focus({ preventScroll: true });
  }

  drawCount(tab);
  if (tab.tryInput.value.trim() !== '') tab.preview.call();
}

/** Builds one row, with its parts, for a rule. */
function makeRow(tab: Instance, rule: TidyRule): Row {
  const enabled = el('input', { type: 'checkbox', class: 'ev-toggle' });
  const up = el('button', { type: 'button', class: 'td-step', title: 'Move up', 'aria-label': 'Move up' }, '▲');
  const down = el('button', { type: 'button', class: 'td-step', title: 'Move down', 'aria-label': 'Move down' }, '▼');
  const kind = el('td');
  const find = el('td', { class: 'td-text' });
  const replace = el('td', { class: 'td-text' });
  const options = el('td');
  const hits = el('td', { class: 'mt-num' });
  const madeBy = el('td');
  const note = el('td', { class: 'td-note' });
  const edit = button('Edit', () => openEditor(tab, rule.id));
  const del = button('Delete', () => void deleteRule(tab, rule.id), 'danger');
  edit.classList.add('td-small');
  del.classList.add('td-small');
  const delWrap = el('span', {}, del);

  const tr = el('tr', { class: 'mt-row', 'data-rule-id': rule.id },
    el('td', { class: 'td-on' }, enabled),
    el('td', { class: 'td-order' }, up, down),
    kind, find, replace, options, hits, madeBy, note,
    el('td', { class: 'td-actions' }, edit, delWrap),
  );
  const row: Row = {
    id: rule.id, rule, tr, editorTr: null, editor: null, sig: '',
    parts: { enabled, up, down, kind, find, replace, options, hits, madeBy, note, edit, del, delWrap },
  };
  on(enabled, 'change', () => void switchRule(tab, row, enabled.checked));
  on(up, 'click', () => void moveRule(tab, row.id, 'up'));
  on(down, 'click', () => void moveRule(tab, row.id, 'down'));
  on(tr, 'click', (event) => {
    const target = event.target;
    if (target instanceof Element && target.closest('button, a, select, input, label, textarea')) return;
    openEditor(tab, row.id);
  });
  updateRow(row, rule);
  return row;
}

/** Sets a row's parts from a rule, in place, so a checkbox or button the person is using keeps its focus. */
function updateRow(row: Row, rule: TidyRule): void {
  const p = row.parts;
  row.rule = rule;
  row.sig = rowSignature(rule);
  const name = ruleName(rule);
  p.enabled.checked = rule.enabled;
  p.enabled.setAttribute('aria-label', `On: ${name}`);
  p.up.setAttribute('aria-label', `Move up: ${name}`);
  p.down.setAttribute('aria-label', `Move down: ${name}`);
  p.kind.textContent = kindLabel(rule.kind);
  setCell(p.find, findCell(rule), rule.find);
  setCell(p.replace, replaceCell(rule), rule.replace);
  const optionNames = optionsOn(rule);
  p.options.textContent = !hasOptions(rule) ? '—' : optionNames.length === 0 ? 'None' : optionNames.join(', ');
  p.hits.textContent = String(rule.hits);
  p.madeBy.textContent = sourceLabel(rule.source);
  p.madeBy.classList.toggle('td-badge', rule.source === 'builtIn');
  p.note.textContent = rule.note;
  p.note.title = rule.note;
  p.edit.setAttribute('aria-label', `Edit: ${name}`);
  const deletable = canDelete(rule);
  p.del.disabled = !deletable;
  p.del.setAttribute('aria-label', `Delete: ${name}`);
  p.del.title = deletable ? '' : STARTING_RULE_NOTE;
  p.delWrap.title = deletable ? '' : STARTING_RULE_NOTE;
  row.tr.classList.toggle('td-off', !rule.enabled);
}

/** A table cell that shows a short text, with the full text on hover, and a muted dash or note when there is none. */
function setCell(cell: HTMLElement, shown: string, full: string): void {
  cell.textContent = shown;
  cell.title = full;
  cell.classList.toggle('td-muted', shown === '—' || shown === '(nothing)');
}

// ---- Row actions ----

/** The newest copy of a rule the page holds, or null when it is gone. */
function latestOf(tab: Instance, id: string): TidyRule | null {
  return tab.rules.find((r) => r.id === id) ?? null;
}

async function switchRule(tab: Instance, row: Row, value: boolean): Promise<void> {
  const latest = latestOf(tab, row.id);
  if (latest === null) return;
  say(tab, '');
  try {
    setRules(tab, await saveTidyRule({ ...latest, enabled: value }));
  } catch (error: unknown) {
    row.parts.enabled.checked = latest.enabled;
    say(tab, failureText(error, 'The rule was not changed. Try again.'), 'problem');
  }
}

async function moveRule(tab: Instance, id: string, direction: 'up' | 'down'): Promise<void> {
  const to = moveTarget(tab.rules, id, direction);
  if (to === null) return;
  say(tab, '');
  try {
    setRules(tab, await moveTidyRule(id, to));
  } catch (error: unknown) {
    say(tab, failureText(error, 'The rule was not moved. Try again.'), 'problem');
  }
}

async function deleteRule(tab: Instance, id: string): Promise<void> {
  const rule = latestOf(tab, id);
  if (rule === null || !canDelete(rule)) return;
  const yes = await confirmAction(`Delete the rule "${ruleName(rule)}"?`, 'Delete');
  if (!yes || tab.disposed) return;
  say(tab, '');
  try {
    setRules(tab, await deleteTidyRule(id));
  } catch (error: unknown) {
    say(tab, failureText(error, 'The rule was not deleted. Try again.'), 'problem');
  }
}

// ---- The editor ----

/** Opens the inline editor under a rule's row; if it is open already, focuses it. */
function openEditor(tab: Instance, id: string): void {
  const row = tab.rows.get(id);
  if (row === undefined) return;
  if (row.editor !== null) {
    row.editor.focus();
    return;
  }
  const rule = row.rule;
  const editor = buildEditor({
    rule,
    isNew: false,
    onSave: async (edited) => {
      const latest = latestOf(tab, id);
      if (latest === null) throw new Error('That rule is gone. Close this box.');
      setRules(tab, await saveTidyRule(ruleToSave(latest, edited, false)));
      closeEditor(row);
      say(tab, 'Saved.', 'ok');
    },
    onCancel: () => closeEditor(row),
  });
  const td = el('td', { colspan: '10' }, editor.root);
  const editorTr = el('tr', { class: 'td-editor-row' }, td);
  row.editor = editor;
  row.editorTr = editorTr;
  row.tr.classList.add('mt-open');
  row.tr.after(editorTr);
  editor.focus();
}

/** Takes an editor away and puts the focus on the row's Edit button. */
function closeEditor(row: Row): void {
  row.editorTr?.remove();
  row.editorTr = null;
  row.editor = null;
  row.tr.classList.remove('mt-open');
  row.parts.edit.focus({ preventScroll: true });
}

/** Opens the editor for a new rule above the table. */
function openNewEditor(tab: Instance): void {
  if (tab.newEditor !== null) {
    tab.newEditor.focus();
    return;
  }
  say(tab, '');
  const editor = buildEditor({
    rule: blankRule('replace'),
    isNew: true,
    onSave: async (edited) => {
      const before = new Set(tab.rules.map((r) => r.id));
      const table = await saveTidyRule(ruleToSave(blankRule(edited.kind), edited, true));
      setRules(tab, table);
      closeNewEditor(tab);
      const added = table.find((r) => !before.has(r.id));
      const row = added === undefined ? undefined : tab.rows.get(added.id);
      if (row !== undefined) {
        row.tr.scrollIntoView({ block: 'nearest' });
        row.tr.classList.add('td-new');
      }
      say(tab, 'Rule added at the end of the table.', 'ok');
    },
    onCancel: () => closeNewEditor(tab),
  });
  tab.newEditor = editor;
  tab.newHost.append(editor.root);
  editor.focus();
}

function closeNewEditor(tab: Instance): void {
  tab.newEditor?.root.remove();
  tab.newEditor = null;
}

/** What buildEditor needs. `onSave` rejects with the core's sentence when the rule is refused. */
interface EditorOptions {
  rule: TidyRule;
  isNew: boolean;
  onSave(edited: EditFields): Promise<void>;
  onCancel(): void;
}

/**
 * Builds the editor: only the boxes the kind uses, Save and Cancel, and a line for the core's refusal.
 * A refused save keeps the editor open with what the person typed.
 */
function buildEditor(options: EditorOptions): Editor {
  const { rule, isNew } = options;
  const draft: EditFields = {
    kind: rule.kind,
    find: rule.find,
    replace: rule.replace,
    wholeWords: rule.wholeWords,
    matchCase: rule.matchCase,
    note: rule.note,
    enabled: true,
  };
  let saving = false;

  const help = el('p', { class: 'ev-help' });
  const fieldsBox = el('div', { class: 'td-field' });
  const stale = el('p', { class: 'td-stale', role: 'status' });
  const errorLine = el('p', { class: 'td-error', role: 'alert' });
  const root = el('div', { class: isNew ? 'td-editor td-editor-new' : 'td-editor' });

  /** A labelled text box that writes into the draft as the person types. */
  const textBox = (label: string, value: string, max: number, write: (v: string) => void): HTMLElement => {
    const input = el('input', { class: 'ev-input', type: 'text', maxlength: String(max), autocomplete: 'off', spellcheck: 'false' });
    input.value = value;
    on(input, 'input', () => write(input.value));
    return el('label', { class: 'td-field' }, el('span', { class: 'ev-label' }, label), input);
  };
  const checkBox = (label: string, value: boolean, write: (v: boolean) => void): HTMLElement => {
    const input = el('input', { type: 'checkbox' });
    input.checked = value;
    on(input, 'change', () => write(input.checked));
    return el('label', {}, input, el('span', {}, label));
  };

  const renderFields = (): void => {
    const f = fieldsFor(draft.kind);
    clear(fieldsBox);
    help.textContent = kindHelp(draft.kind);
    if (f.find) fieldsBox.append(textBox(findLabel(draft.kind), draft.find, 500, (v) => { draft.find = v; }));
    if (usesAction(draft.kind)) {
      // A layout rule's Replace is one of five actions, chosen from a list.
      const select = el('select', { class: 'ev-select', 'aria-label': 'What the phrases do' });
      if (!LAYOUT_ACTIONS.some((a) => a.value === draft.replace)) {
        select.append(el('option', { value: draft.replace }, draft.replace === '' ? '(choose an action)' : draft.replace));
      }
      for (const action of LAYOUT_ACTIONS) select.append(el('option', { value: action.value }, action.label));
      select.value = draft.replace;
      on(select, 'change', () => { draft.replace = select.value; });
      fieldsBox.append(el('label', { class: 'td-field' }, el('span', { class: 'ev-label' }, 'What the phrases do'), select));
    } else if (f.replace) {
      const label = draft.kind === 'pattern'
        ? 'Replace with (you can use $1 for the first group)'
        : draft.kind === 'punctuation'
          ? 'The mark to put in (leave empty to use each phrase\'s usual mark)'
          : 'Replace with';
      fieldsBox.append(textBox(label, draft.replace, 500, (v) => { draft.replace = v; }));
    }
    if (f.wholeWords || f.matchCase) {
      const checks = el('div', { class: 'td-checks' });
      if (f.wholeWords) checks.append(checkBox('Whole words only', draft.wholeWords, (v) => { draft.wholeWords = v; }));
      if (f.matchCase) checks.append(checkBox('Match capital letters', draft.matchCase, (v) => { draft.matchCase = v; }));
      fieldsBox.append(checks);
    }
    fieldsBox.append(textBox('Note (why this rule exists, optional)', draft.note, 300, (v) => { draft.note = v; }));
    if (isNew) {
      fieldsBox.append(checkBox('Switch it on', draft.enabled, (v) => { draft.enabled = v; }));
    }
  };

  // The kind: a picker for a new rule, plain words for a rule that exists (its kind cannot change here).
  let kindRow: HTMLElement;
  if (isNew) {
    const select = el('select', { class: 'ev-select', 'aria-label': 'What the rule does' });
    for (const kind of ADDABLE_KINDS) select.append(el('option', { value: kind }, kindLabel(kind)));
    select.value = draft.kind;
    on(select, 'change', () => {
      const previous = draft.kind;
      draft.kind = select.value as TidyKind;
      // The suggested words follow the kind while the person has not typed their own.
      if (draft.find === blankRule(previous).find) draft.find = blankRule(draft.kind).find;
      // The Replace box becomes the action picker for a layout rule, and goes back to text when it is not one.
      if (usesAction(draft.kind) && !LAYOUT_ACTIONS.some((a) => a.value === draft.replace)) draft.replace = blankRule('layout').replace;
      if (usesAction(previous) && !usesAction(draft.kind)) draft.replace = '';
      renderFields();
    });
    kindRow = el('label', { class: 'td-field' }, el('span', { class: 'ev-label' }, 'What the rule does'), select);
  } else {
    kindRow = el('p', { class: 'ev-label' }, kindLabel(rule.kind));
  }

  const save = button('Save', () => void doSave(), 'primary');
  const cancel = button('Cancel', () => options.onCancel());

  async function doSave(): Promise<void> {
    if (saving) return;
    saving = true;
    save.disabled = true;
    errorLine.textContent = '';
    try {
      await options.onSave({ ...draft });
    } catch (error: unknown) {
      // The core's own sentence, under the editor; the editor and the text stay.
      errorLine.textContent = failureText(error, 'The rule was not saved. Try again.');
    } finally {
      saving = false;
      save.disabled = false;
    }
  }

  on(root, 'keydown', (event) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      options.onCancel();
    } else if (event.key === 'Enter' && event.target instanceof HTMLInputElement && event.target.type === 'text') {
      event.preventDefault();
      void doSave();
    }
  });

  renderFields();
  root.append(kindRow, help, fieldsBox, stale, errorLine, el('div', { class: 'td-buttons' }, save, cancel));

  return {
    root,
    focus(): void {
      const first = root.querySelector<HTMLElement>('select, input[type="text"]');
      first?.focus({ preventScroll: false });
    },
    changedElsewhere(): void {
      // The note is said once; the boxes keep what was typed.
      if (!isNew && stale.textContent === '') {
        stale.textContent = 'This rule was changed somewhere else while you were editing. Save puts what is in these boxes in its place.';
      }
    },
  };
}
