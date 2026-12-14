// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// tests/model-sort.test.ts
// Tests the pure model sort: the parameter count reading and the ordering of model cards.
import { describe, it, expect } from 'vitest';
import { defaultAscending, nextSort, parameterCount, parameterShort, sortCards } from '../src/ui/model-sort';
import type { ModelCard } from '../src/types/models';

/**
 * Makes a card holding only the fields the sort reads.
 * CHOICE: the cards carry id, name and downloadBytes only; the sort reads no other field.
 */
function makeCard(id: string, name: string, downloadBytes: number): ModelCard {
  return { info: { id, name, downloadBytes } } as unknown as ModelCard;
}

/** Makes a card with the fields the parameters, memory and made-in sorts read. */
function makeFull(id: string, parameters: string, memoryBytes: number, madeIn = ''): ModelCard {
  return { info: { id, name: id, parameters, memoryBytes, downloadBytes: 0, madeIn } } as unknown as ModelCard;
}

describe('model sort', () => {
  it('reads "809 million" and "1.5 billion" as counts and gives NaN for other text', () => {
    expect(parameterCount('809 million')).toBe(809000000);
    expect(parameterCount('1.5 billion')).toBe(1500000000);
    expect(Number.isNaN(parameterCount('lots'))).toBe(true);
  });

  it('sorts by download size ascending, then descending', () => {
    const cards = [
      makeCard('m-2', 'Two', 200),
      makeCard('m-1', 'One', 100),
      makeCard('m-3', 'Three', 300),
    ];
    const ascending = sortCards(cards, 'download', true).map((c) => c.info.id);
    expect(ascending).toEqual(['m-1', 'm-2', 'm-3']);

    const descending = sortCards(cards, 'download', false).map((c) => c.info.id);
    expect(descending).toEqual(['m-3', 'm-2', 'm-1']);
  });

  it('sorts by name ignoring case', () => {
    // Case-sensitive order would put "Beta" and "Gamma" before "alpha"; ignoring case puts "alpha" first.
    const cards = [
      makeCard('m-1', 'Beta', 1),
      makeCard('m-2', 'alpha', 2),
      makeCard('m-3', 'Gamma', 3),
    ];
    const sorted = sortCards(cards, 'name', true).map((c) => c.info.id);
    expect(sorted).toEqual(['m-2', 'm-1', 'm-3']);
  });

  it('breaks ties by id', () => {
    // CHOICE: the tie case is checked in ascending order only.
    const cards = [
      makeCard('m-2', 'Two', 100),
      makeCard('m-1', 'One', 100),
      makeCard('m-3', 'Three', 50),
    ];
    const sorted = sortCards(cards, 'download', true).map((c) => c.info.id);
    expect(sorted).toEqual(['m-3', 'm-1', 'm-2']);
  });

  it('does not change the input array', () => {
    const cards = [
      makeCard('m-2', 'Beta', 200),
      makeCard('m-1', 'Alpha', 100),
      makeCard('m-3', 'Gamma', 300),
    ];
    const before = cards.map((c) => c.info.id);
    const result = sortCards(cards, 'name', true);
    expect(cards.map((c) => c.info.id)).toEqual(before);
    expect(result).not.toBe(cards);
    expect(result.length).toBe(cards.length);
  });

  it('reads parameters in any unit and ignores trailing words', () => {
    expect(parameterCount('600 million')).toBe(600000000);
    expect(parameterCount('2 billion')).toBe(2000000000);
    expect(parameterCount('1.5 billion')).toBe(1500000000);
    expect(parameterCount('7 billion, about 1 billion at work for each word')).toBe(7000000000);
    expect(parameterCount('500 thousand')).toBe(500000);
    expect(parameterCount('1.2B')).toBe(1200000000);
    expect(Number.isNaN(parameterCount(''))).toBe(true);
  });

  it('shows the first count of a long parameters line in the table', () => {
    expect(parameterShort('7 billion, about 1 billion at work for each word')).toBe('7 billion');
    expect(parameterShort('809 million')).toBe('809 million');
    expect(parameterShort('not stated')).toBe('not stated');
  });

  it('sorts parameters by value, not as text, across million and billion', () => {
    // As text "1.5 billion" < "2 billion" < "600 million" < "809 million"; by value 600 million is smallest.
    const cards = [
      makeFull('a', '809 million', 1),
      makeFull('b', '2 billion', 1),
      makeFull('c', '600 million', 1),
      makeFull('d', '1.5 billion', 1),
      makeFull('e', '7 billion, about 1 billion at work for each word', 1),
    ];
    expect(sortCards(cards, 'parameters', true).map((c) => c.info.id)).toEqual(['c', 'a', 'd', 'b', 'e']);
    expect(sortCards(cards, 'parameters', false).map((c) => c.info.id)).toEqual(['e', 'b', 'd', 'a', 'c']);
  });

  it('sorts memory by value in both directions', () => {
    const cards = [makeFull('a', '', 900_000_000), makeFull('b', '', 3_100_000_000), makeFull('c', '', 1_200_000_000)];
    expect(sortCards(cards, 'memory', true).map((c) => c.info.id)).toEqual(['a', 'c', 'b']);
    expect(sortCards(cards, 'memory', false).map((c) => c.info.id)).toEqual(['b', 'c', 'a']);
  });

  it('keeps cards with no value at the foot in either direction', () => {
    const cards = [makeFull('x', 'unknown', 5), makeFull('a', '1 billion', 1), makeFull('b', '2 billion', 1)];
    expect(sortCards(cards, 'parameters', true).map((c) => c.info.id)).toEqual(['a', 'b', 'x']);
    expect(sortCards(cards, 'parameters', false).map((c) => c.info.id)).toEqual(['b', 'a', 'x']);
    const named = [makeFull('p', '', 1, ''), makeFull('q', '', 1, 'Norway'), makeFull('r', '', 1, 'France')];
    expect(sortCards(named, 'madeIn', true).map((c) => c.info.id)).toEqual(['r', 'q', 'p']);
    expect(sortCards(named, 'madeIn', false).map((c) => c.info.id)).toEqual(['q', 'r', 'p']);
  });

  it('starts sizes largest first and text A to Z, and reverses on a second click', () => {
    expect(defaultAscending('download')).toBe(false);
    expect(defaultAscending('parameters')).toBe(false);
    expect(defaultAscending('memory')).toBe(false);
    expect(defaultAscending('name')).toBe(true);
    const first = nextSort({ key: 'name', ascending: true }, 'memory');
    expect(first).toEqual({ key: 'memory', ascending: false });
    expect(nextSort(first, 'memory')).toEqual({ key: 'memory', ascending: true });
    expect(nextSort(first, 'name')).toEqual({ key: 'name', ascending: true });
    expect(nextSort({ key: 'name', ascending: true }, 'name')).toEqual({ key: 'name', ascending: false });
  });

  it('compares numbers in names by value', () => {
    const cards = [makeCard('a', 'Model 10', 1), makeCard('b', 'Model 2', 1)];
    expect(sortCards(cards, 'name', true).map((c) => c.info.id)).toEqual(['b', 'a']);
  });
});
