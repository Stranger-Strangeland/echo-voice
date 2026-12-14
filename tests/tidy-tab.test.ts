// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// tests/tidy-tab.test.ts
// Tests the pure logic behind the Tidy tab (src/ui/tidy-rows.ts and kindHelp in src/ui/tidy-text.ts):
// row patching by id, ordering, what a starting rule allows, the save payload, the debounce and the plain words.
import { describe, it, expect, vi, afterEach } from 'vitest';
import {
  MAX_RULES, STARTING_RULE_NOTE, canDelete, contentKey, countLine, debounce, failureText, findCell, hasOptions,
  moveTarget, optionsOn, planRows, reorderSteps, replaceCell, ruleToSave, rowSignature,
} from '../src/ui/tidy-rows';
import type { EditFields } from '../src/ui/tidy-rows';
import { ADDABLE_KINDS, blankRule, kindHelp } from '../src/ui/tidy-text';
import type { TidyKind, TidyRule } from '../src/types/tidy';

const rule = (id: string, over: Partial<TidyRule> = {}): TidyRule => ({
  ...blankRule('remove'), id, find: 'like', createdUtc: '2026-12-14T00:00:00Z', ...over,
});
const start = (id: string, kind: TidyKind): TidyRule => rule(id, { kind, source: 'builtIn', find: '' });

describe('canDelete and moveTarget', () => {
  it('lets a starting rule be switched off but not deleted', () => {
    expect(canDelete(start('builtin-spacing', 'spacing'))).toBe(false);
    expect(canDelete(rule('r-1'))).toBe(true);
    expect(canDelete(rule('r-2', { source: 'mcp' }))).toBe(true);
    expect(STARTING_RULE_NOTE).toMatch(/switch/);
  });

  it('disables up at the top and down at the bottom, and knows nothing of an unknown id', () => {
    const rules = [rule('a'), rule('b'), rule('c')];
    expect(moveTarget(rules, 'a', 'up')).toBeNull();
    expect(moveTarget(rules, 'a', 'down')).toBe(1);
    expect(moveTarget(rules, 'b', 'up')).toBe(0);
    expect(moveTarget(rules, 'c', 'down')).toBeNull();
    expect(moveTarget(rules, 'c', 'up')).toBe(1);
    expect(moveTarget(rules, 'zzz', 'up')).toBeNull();
    expect(moveTarget([rule('only')], 'only', 'down')).toBeNull();
  });
});

describe('planRows', () => {
  const sigs = (rules: TidyRule[]): Map<string, string> => new Map(rules.map((r) => [r.id, rowSignature(r)]));

  it('finds nothing to do when the table is the same', () => {
    const rules = [rule('a'), rule('b')];
    expect(planRows(sigs(rules), rules)).toEqual({ remove: [], add: [], change: [], order: ['a', 'b'] });
  });

  it('adds, removes and changes by id, and reports the new order', () => {
    const before = [rule('a'), rule('b'), rule('c')];
    const after = [rule('c', { hits: 4 }), rule('a'), rule('d')];
    expect(planRows(sigs(before), after)).toEqual({ remove: ['b'], add: ['d'], change: ['c'], order: ['c', 'a', 'd'] });
  });

  it('sees every shown field in the signature, and ignores what is not shown', () => {
    const base = rule('a');
    const shown: Partial<TidyRule>[] = [
      { enabled: false }, { kind: 'replace' }, { find: 'x' }, { replace: 'y' }, { wholeWords: false },
      { matchCase: true }, { note: 'n' }, { source: 'mcp' }, { hits: 1 },
    ];
    for (const over of shown) expect(rowSignature({ ...base, ...over })).not.toBe(rowSignature(base));
    expect(rowSignature({ ...base, createdUtc: '2027-01-01T00:00:00Z' })).toBe(rowSignature(base));
  });
});

describe('reorderSteps', () => {
  /** Applies the steps to a list the way the page does, to check they reach the wanted order. */
  function apply(current: string[], wanted: string[]): { result: string[]; steps: number } {
    const line = [...current];
    const steps = reorderSteps(current, wanted);
    for (const step of steps) {
      line.splice(line.indexOf(step.id), 1);
      const at = step.before === null ? line.length : line.indexOf(step.before);
      line.splice(at, 0, step.id);
    }
    return { result: line, steps: steps.length };
  }

  it('does nothing when the order is right', () => {
    expect(reorderSteps(['a', 'b', 'c'], ['a', 'b', 'c'])).toEqual([]);
  });

  it('moves one row for one step up or down', () => {
    expect(apply(['a', 'b', 'c'], ['b', 'a', 'c'])).toEqual({ result: ['b', 'a', 'c'], steps: 1 });
    expect(apply(['a', 'b', 'c'], ['a', 'c', 'b'])).toEqual({ result: ['a', 'c', 'b'], steps: 1 });
  });

  it('reaches any wanted order, and never moves more rows than there are', () => {
    const ids = ['a', 'b', 'c', 'd', 'e', 'f'];
    let seed = 7;
    const next = (): number => (seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648;
    for (let round = 0; round < 200; round++) {
      const wanted = [...ids].sort(() => next() - 0.5);
      const out = apply(ids, wanted);
      expect(out.result).toEqual(wanted);
      expect(out.steps).toBeLessThanOrEqual(ids.length);
    }
  });

  it('puts a new row last when it was appended and belongs last', () => {
    expect(reorderSteps(['a', 'b', 'new'], ['a', 'b', 'new'])).toEqual([]);
  });
});

describe('the cells of a row', () => {
  it('shows a dash where a kind has no Find or Replace box, and (nothing) for an empty replacement', () => {
    expect(findCell(start('builtin-spacing', 'spacing'))).toBe('—');
    expect(findCell(rule('a', { find: 'um, uh' }))).toBe('um, uh');
    expect(replaceCell(rule('a', { kind: 'remove' }))).toBe('—');
    expect(replaceCell(rule('a', { kind: 'replace', replace: '' }))).toBe('(nothing)');
    expect(replaceCell(rule('a', { kind: 'pattern', replace: '$1' }))).toBe('$1');
    expect(replaceCell(rule('a', { kind: 'layout', replace: 'bullet' }))).toBe('Bullet (- )');
    expect(replaceCell(rule('a', { kind: 'layout', replace: 'paragraph' }))).toBe('Blank line');
    // A spoken-punctuation rule shows its mark, or says each phrase gives its usual one.
    expect(replaceCell(rule('a', { kind: 'punctuation', replace: '' }))).toBe('(usual mark)');
    expect(replaceCell(rule('a', { kind: 'punctuation', replace: '~' }))).toBe('~');
  });

  it('lists only the options that apply to the kind and are on', () => {
    expect(optionsOn(rule('a', { kind: 'replace', wholeWords: true, matchCase: true }))).toEqual(['Whole words', 'Match case']);
    expect(optionsOn(rule('a', { kind: 'pattern', wholeWords: true, matchCase: true }))).toEqual(['Match case']);
    expect(optionsOn(rule('a', { kind: 'remove', wholeWords: false, matchCase: false }))).toEqual([]);
    expect(optionsOn(start('s', 'spacing'))).toEqual([]);
    expect(hasOptions(start('s', 'sentenceCase'))).toBe(false);
    expect(hasOptions(rule('a', { kind: 'repeatedWords' }))).toBe(true);
  });

  it('counts rules against the limit of 200', () => {
    expect(MAX_RULES).toBe(200);
    expect(countLine(1)).toBe('1 rule (200 at most)');
    expect(countLine(4)).toBe('4 rules (200 at most)');
  });
});

describe('ruleToSave', () => {
  const edited = (over: Partial<EditFields> = {}): EditFields => ({
    kind: 'replace', find: 'teh', replace: 'the', wholeWords: true, matchCase: false, note: 'typo', enabled: true, ...over,
  });

  it('lays the shown boxes over the newest rule and keeps its id, source and counts', () => {
    const latest = rule('r-9', { kind: 'replace', find: 'old', source: 'mcp', hits: 7, enabled: false });
    const saved = ruleToSave(latest, edited(), false);
    expect(saved).toMatchObject({ id: 'r-9', source: 'mcp', hits: 7, find: 'teh', replace: 'the', note: 'typo' });
    // A switch made elsewhere while the editor was open is not undone.
    expect(saved.enabled).toBe(false);
    expect(saved.kind).toBe('replace');
  });

  it('leaves alone a box the kind does not show', () => {
    const spacing = start('builtin-spacing', 'spacing');
    const saved = ruleToSave({ ...spacing, find: 'kept', replace: 'kept too' }, edited({ kind: 'spacing', find: 'typed', replace: 'typed', note: 'my note' }), false);
    expect(saved.find).toBe('kept');
    expect(saved.replace).toBe('kept too');
    expect(saved.note).toBe('my note');
    expect(saved.source).toBe('builtIn');
  });

  it('takes the kind and the switch from the editor for a new rule, and no id', () => {
    const saved = ruleToSave(blankRule('pattern'), edited({ kind: 'pattern', find: '\\bum\\b', enabled: false }), true);
    expect(saved).toMatchObject({ id: '', kind: 'pattern', enabled: false, find: '\\bum\\b', source: 'person' });
  });

  it('saves a layout rule\'s phrases and its action', () => {
    const saved = ruleToSave(blankRule('layout'), edited({ kind: 'layout', find: 'new bullet, dash', replace: 'numbered' }), true);
    expect(saved).toMatchObject({ kind: 'layout', find: 'new bullet, dash', replace: 'numbered' });
    const own = start('builtin-layout-bullet', 'layout');
    const again = ruleToSave({ ...own, find: 'a', replace: 'bullet' }, edited({ kind: 'layout', find: 'b, c', replace: 'subBullet' }), false);
    expect(again).toMatchObject({ find: 'b, c', replace: 'subBullet' });
  });

  it('notices a rule whose text changed, and not one whose count or switch changed', () => {
    const a = rule('a');
    expect(contentKey({ ...a, hits: 5, enabled: false })).toBe(contentKey(a));
    expect(contentKey({ ...a, find: 'else' })).not.toBe(contentKey(a));
    expect(contentKey({ ...a, note: 'else' })).not.toBe(contentKey(a));
  });
});

describe('kindHelp', () => {
  it('explains each kind in one short line, naming the kind first', () => {
    const kinds: TidyKind[] = [...ADDABLE_KINDS, 'spacing', 'sentenceCase'];
    for (const kind of kinds) {
      const line = kindHelp(kind);
      expect(line.length).toBeGreaterThan(20);
      expect(line.length).toBeLessThan(180);
      expect(line.split('. ').length).toBeLessThanOrEqual(3);
    }
    expect(kindHelp('remove')).toMatch(/takes out/);
    expect(kindHelp('pattern')).toMatch(/regular expression/);
    expect(kindHelp('replace')).toMatch(/swaps/);
    expect(kindHelp('punctuation')).toMatch(/"dot" and "period"/i);
  });
});

describe('the words for a failed call', () => {
  it('uses the core\'s sentence for a refusal and a plain one when there is none', () => {
    expect(failureText('A pattern needs something to look for.', 'x')).toBe('A pattern needs something to look for.');
    expect(failureText(new Error('boom'), 'x')).toBe('boom');
    expect(failureText(undefined, 'Try again.')).toBe('Try again.');
    expect(failureText('  ', 'Try again.')).toBe('Try again.');
  });
});

describe('debounce', () => {
  afterEach(() => vi.useRealTimers());

  it('runs once with the newest arguments after the pause', () => {
    vi.useFakeTimers();
    const seen: string[] = [];
    const later = debounce((text: string) => seen.push(text), 250);
    later.call('a');
    vi.advanceTimersByTime(200);
    later.call('ab');
    vi.advanceTimersByTime(200);
    expect(seen).toEqual([]);
    vi.advanceTimersByTime(60);
    expect(seen).toEqual(['ab']);
    vi.advanceTimersByTime(1000);
    expect(seen).toEqual(['ab']);
  });

  it('can be flushed or cancelled', () => {
    vi.useFakeTimers();
    let n = 0;
    const later = debounce(() => { n += 1; }, 250);
    later.call();
    later.flush();
    expect(n).toBe(1);
    later.call();
    later.cancel();
    vi.advanceTimersByTime(1000);
    expect(n).toBe(1);
    later.flush();
    expect(n).toBe(1);
  });
});
