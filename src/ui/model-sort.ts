// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/model-sort.ts
// Sorting and parameter counting for the model table of Settings > Model.

import type { ModelCard } from '../types/models';

/** The columns the model table can be sorted by. */
export type ModelSortKey = 'name' | 'madeIn' | 'parameters' | 'download' | 'memory';

/** The column and direction the table is sorted by. */
export interface ModelSort {
  key: ModelSortKey;
  ascending: boolean;
}

/** The units a parameters line can use, with what each one means as a number. */
const UNITS: Record<string, number> = {
  thousand: 1_000,
  k: 1_000,
  million: 1_000_000,
  m: 1_000_000,
  billion: 1_000_000_000,
  b: 1_000_000_000,
  trillion: 1_000_000_000_000,
  t: 1_000_000_000_000,
};

/**
 * Reads the first count in a parameters line such as "809 million", "1.5 billion" or
 * "7 billion, about 1 billion at work for each word" as a whole number of parameters.
 * Returns NaN when the line holds no such count.
 */
export function parameterCount(text: string): number {
  const found = /(\d+(?:\.\d+)?)\s*(thousand|million|billion|trillion|k|m|b|t)\b/i.exec(text);
  if (!found) return NaN;
  return Number(found[1]) * UNITS[found[2].toLowerCase()];
}

/** The count at the start of a parameters line as the table shows it ("7 billion"), or the whole line when it has none. */
export function parameterShort(text: string): string {
  const found = /^\s*(\d+(?:\.\d+)?\s*(?:thousand|million|billion|trillion))\b/i.exec(text);
  return found ? found[1] : text.trim();
}

/** True for the columns that hold a size, which compare as numbers. */
export function isNumberKey(key: ModelSortKey): boolean {
  return key === 'download' || key === 'memory' || key === 'parameters';
}

/** The direction a column starts in: sizes largest first, text A to Z. */
export function defaultAscending(key: ModelSortKey): boolean {
  return !isNumberKey(key);
}

/**
 * The sort after a click on a column heading: the same column reverses,
 * another column starts in its own first direction.
 */
export function nextSort(current: ModelSort, clicked: ModelSortKey): ModelSort {
  if (current.key === clicked) return { key: clicked, ascending: !current.ascending };
  return { key: clicked, ascending: defaultAscending(clicked) };
}

/** The text a text column compares on, or '' when the card has none. */
function sortText(card: ModelCard, key: ModelSortKey): string {
  const text = key === 'madeIn' ? card.info.madeIn : card.info.name;
  return (text ?? '').trim();
}

/** The number a size column compares on, or NaN when the card has none. */
function sortNumber(card: ModelCard, key: ModelSortKey): number {
  switch (key) {
    case 'download':
      return Number(card.info.downloadBytes);
    case 'memory':
      return Number(card.info.memoryBytes);
    case 'parameters':
      return parameterCount(card.info.parameters ?? '');
    default:
      return NaN;
  }
}

const collator = new Intl.Collator('en', { sensitivity: 'base', numeric: true });

/**
 * Sorts a copy of the cards by the given key, ascending or descending.
 * Size columns compare by value, text columns ignore case. A card with no value
 * for the key stays at the foot in either direction. Ties go by info.id, ascending.
 */
export function sortCards(
  cards: readonly ModelCard[],
  key: ModelSortKey,
  ascending: boolean,
): ModelCard[] {
  const numeric = isNumberKey(key);
  const sorted = cards.slice();
  sorted.sort((a, b) => {
    let order: number;
    if (numeric) {
      const x = sortNumber(a, key);
      const y = sortNumber(b, key);
      const xMissing = Number.isNaN(x);
      const yMissing = Number.isNaN(y);
      if (xMissing || yMissing) {
        if (xMissing && yMissing) order = 0;
        else return xMissing ? 1 : -1;
      } else {
        order = x < y ? -1 : x > y ? 1 : 0;
      }
    } else {
      const x = sortText(a, key);
      const y = sortText(b, key);
      if (x === '' || y === '') {
        if (x === '' && y === '') order = 0;
        else return x === '' ? 1 : -1;
      } else {
        order = collator.compare(x, y);
      }
    }
    if (order !== 0) return ascending ? order : -order;
    if (a.info.id < b.info.id) return -1;
    if (b.info.id < a.info.id) return 1;
    return 0;
  });
  return sorted;
}
