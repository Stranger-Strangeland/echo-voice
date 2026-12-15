// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// tests/tidy-text.test.ts
// Tests the pure helpers for the Tidy tab in src/ui/tidy-text.ts.

import { describe, it, expect } from 'vitest';

import {
  ADDABLE_KINDS, LAYOUT_ACTIONS, blankRule, fieldsFor, findLabel, firedSummary, kindLabel, layoutActionLabel, ruleName,
  sourceLabel, usesAction,
} from '../src/ui/tidy-text';
import type { TidyKind, TidyRule } from '../src/types/tidy';

const rule = (over: Partial<TidyRule>): TidyRule => ({ ...blankRule('remove'), id: 'r-1', ...over });

describe('tidy-text', () => {
  it('names every kind and labels the Find box only where the kind has one', () => {
    const kinds: TidyKind[] = ['remove', 'replace', 'pattern', 'repeatedWords', 'layout', 'punctuation', 'spacing', 'sentenceCase'];
    for (const kind of kinds) {
      expect(kindLabel(kind).length).toBeGreaterThan(0);
      expect(findLabel(kind) !== '').toBe(fieldsFor(kind).find);
    }
  });

  it('shows the boxes each kind uses', () => {
    expect(fieldsFor('replace')).toEqual({ find: true, replace: true, wholeWords: true, matchCase: true });
    expect(fieldsFor('pattern').wholeWords).toBe(false);
    expect(fieldsFor('spacing')).toEqual({ find: false, replace: false, wholeWords: false, matchCase: false });
    expect(ADDABLE_KINDS).toContain('layout');
    expect(fieldsFor('layout')).toEqual({ find: true, replace: true, wholeWords: false, matchCase: false });
    expect(usesAction('layout')).toBe(true);
    // Spoken punctuation: phrases to say, and the mark in the Replace box (empty: each phrase's usual mark).
    expect(ADDABLE_KINDS).toContain('punctuation');
    expect(fieldsFor('punctuation')).toEqual({ find: true, replace: true, wholeWords: false, matchCase: false });
    expect(usesAction('punctuation')).toBe(false);
    expect(kindLabel('punctuation')).toBe('Spoken punctuation');
    expect(findLabel('punctuation')).toMatch(/Phrases you say/);
    expect(usesAction('replace')).toBe(false);
    expect(ADDABLE_KINDS).not.toContain('spacing');
    expect(ADDABLE_KINDS).not.toContain('sentenceCase');
  });

  it('starts a blank rule on, whole words, with the usual repeat exceptions', () => {
    const blank = blankRule();
    expect(blank).toMatchObject({ id: '', enabled: true, kind: 'replace', wholeWords: true, matchCase: false, source: 'person', hits: 0 });
    expect(blankRule('repeatedWords').find).toBe('had, that, is, bye, so, no');
    expect(blankRule('layout')).toMatchObject({ kind: 'layout', find: '', replace: 'bullet' });
  });

  it('says who made a rule', () => {
    expect(sourceLabel('builtIn')).toBe('Starting rule');
    expect(sourceLabel('person')).toBe('You');
    expect(sourceLabel('mcp')).toBe('Added by a connected app');
  });

  it('names a rule by its note, cut short, else by its kind', () => {
    expect(ruleName(rule({ note: '' }))).toBe('Remove words');
    expect(ruleName(rule({ note: 'Takes out filler sounds. And more.' }))).toBe('Takes out filler sounds.');
    expect(ruleName(rule({ note: 'x'.repeat(60) }))).toHaveLength(40);
  });

  it('summarises what a preview did', () => {
    const rules = [rule({ id: 'a', note: 'Takes out fillers.' }), rule({ id: 'b', kind: 'spacing', note: '' })];
    expect(firedSummary({ text: 'x', fired: [] }, rules)).toBe('No rule changed this text.');
    expect(firedSummary({ text: 'x', fired: [['a', 2], ['b', 1], ['gone', 1]] }, rules)).toBe(
      'Changed by Takes out fillers. (2), Spacing (1), a rule that is gone (1).',
    );
    // Nothing left: the sentence says nothing would be pasted.
    expect(firedSummary({ text: '', fired: [['a', 3]] }, rules)).toBe(
      'Nothing is left, so nothing would be pasted. Changed by Takes out fillers. (3).',
    );
  });

  it('shows a layout action in plain words, and an unknown one as it is', () => {
    expect(LAYOUT_ACTIONS.map((a) => a.value)).toEqual(['lineBreak', 'paragraph', 'bullet', 'numbered', 'subBullet', 'saidNumber', 'joinPauses']);
    expect(layoutActionLabel('bullet')).toBe('Bullet (- )');
    expect(layoutActionLabel('numbered')).toBe('Numbered (1. )');
    expect(layoutActionLabel('lineBreak')).toBe('Line break');
    expect(layoutActionLabel('paragraph')).toBe('Blank line');
    expect(layoutActionLabel(' subBullet ')).toBe('Indented bullet');
    expect(layoutActionLabel('')).toBe('(no action chosen)');
    expect(layoutActionLabel('tab')).toBe('tab');
  });
});

// 2026-12-14: the rule count for the import question.
import { rulesInFile } from '../src/ui/tidy-text';
describe('rulesInFile', () => {
  it('counts the rules in an export file', () => {
    expect(rulesInFile(JSON.stringify({ format: 'echo-voice-tidy-rules', version: 3, rules: [{}, {}] }))).toBe(2);
    expect(rulesInFile('﻿' + JSON.stringify({ format: 'echo-voice-tidy-rules', rules: [] }))).toBe(0);
  });
  it('gives null for anything else', () => {
    expect(rulesInFile('not json')).toBeNull();
    expect(rulesInFile(JSON.stringify({ format: 'other', rules: [] }))).toBeNull();
    expect(rulesInFile(JSON.stringify({ format: 'echo-voice-tidy-rules' }))).toBeNull();
  });
});
