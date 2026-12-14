// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/controls.ts
// Shared labelled controls and confirmation dialogs for the Echo Voice window.
import { el, on } from './dom';
import { lockNote } from './lock';

function lockedNote(locked: boolean): Node[] {
  return locked ? [lockNote()] : [];
}

/** Create a labelled button with the chosen visual style. */
export function button(
  label: string,
  onClick: () => void,
  kind: 'primary' | 'plain' | 'danger' = 'plain',
): HTMLButtonElement {
  const style = kind === 'plain' ? '' : ` ev-button-${kind}`;
  const control = el('button', { type: 'button', class: `ev-button${style}` }, label);
  on(control, 'click', () => onClick());
  return control;
}

/** Create a labelled checkbox row, disabled when its setting is locked. */
export function toggleRow(
  label: string,
  checked: boolean,
  locked: boolean,
  onChange: (value: boolean) => void,
): HTMLElement {
  const input = el('input', { type: 'checkbox', class: 'ev-toggle' });
  input.checked = checked;
  input.disabled = locked;
  on(input, 'change', () => onChange(input.checked));
  // CHOICE: Wrapping labels associate controls without generated element ids.
  return el(
    'div',
    { class: 'ev-row' },
    el('label', { class: 'ev-label' }, input, el('span', {}, label)),
    ...lockedNote(locked),
  );
}

/** Create a labelled select row, disabled when its setting is locked. */
export function selectRow(
  label: string,
  options: { value: string; label: string }[],
  value: string,
  locked: boolean,
  onChange: (value: string) => void,
): HTMLElement {
  const select = el('select', { class: 'ev-select' });
  for (const option of options) {
    select.append(el('option', { value: option.value }, option.label));
  }
  select.value = value;
  select.disabled = locked;
  on(select, 'change', () => onChange(select.value));
  return el(
    'div',
    { class: 'ev-row' },
    el('label', { class: 'ev-label' }, el('span', {}, label), select),
    ...lockedNote(locked),
  );
}

/** Create a labelled slider that previews values while dragging and saves on release. */
export function sliderRow(
  label: string,
  min: number,
  max: number,
  step: number,
  value: number,
  format: (value: number) => string,
  locked: boolean,
  onChange: (value: number) => void,
): HTMLElement {
  const input = el('input', {
    type: 'range',
    class: 'ev-slider',
    min: String(min),
    max: String(max),
    step: String(step),
    value: String(value),
  });
  const shown = el('output', { class: 'ev-help' }, format(value));
  input.disabled = locked;
  on(input, 'input', () => {
    shown.textContent = format(Number(input.value));
  });
  on(input, 'change', () => onChange(Number(input.value)));
  return el(
    'div',
    { class: 'ev-row' },
    el('label', { class: 'ev-label' }, el('span', {}, label), input),
    shown,
    ...lockedNote(locked),
  );
}

/** Create a titled settings section containing the supplied nodes. */
export function section(title: string, ...children: Node[]): HTMLElement {
  return el('section', { class: 'ev-section' }, el('h2', {}, title), ...children);
}

/** Ask for confirmation in a modal dialog, with Escape and Cancel both declining. */
export function confirmAction(message: string, confirmLabel: string): Promise<boolean> {
  return new Promise<boolean>((resolve) => {
    const dialog = el('dialog', { class: 'ev-dialog', 'aria-label': message });
    let settled = false;
    const finish = (confirmed: boolean): void => {
      if (settled) return;
      settled = true;
      dialog.close();
      dialog.remove();
      resolve(confirmed);
    };
    const cancel = button('Cancel', () => finish(false));
    const confirm = button(confirmLabel, () => finish(true), 'primary');
    // CHOICE: Cancel comes first so the destructive action is never the default.
    dialog.append(
      el('p', {}, message),
      el('div', { class: 'ev-toast-buttons' }, cancel, confirm),
    );
    on(dialog, 'cancel', (event) => {
      event.preventDefault();
      finish(false);
    });
    on(dialog, 'close', () => finish(false));
    document.body.append(dialog);
    dialog.showModal();
  });
}
