// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// tests/pill.test.ts: the pill's level-to-bar mapping (2026-12-14).
import { describe, it, expect } from 'vitest';
import { barHeight } from '../src/pill/pill';

describe('barHeight', () => {
  it('keeps a quiet room at the floor and fills with speech', () => {
    expect(barHeight(0)).toBe(0);
    expect(barHeight(0.25)).toBe(0); // about -45 dBFS, room noise
    expect(barHeight(0.7)).toBeGreaterThan(0.6); // about -18 dBFS, speech
    expect(barHeight(1)).toBe(1);
  });
  it('survives bad values', () => {
    expect(barHeight(Number.NaN)).toBe(0);
    expect(barHeight(5)).toBe(1);
    expect(barHeight(-1)).toBe(0);
  });
});

import { RelativeLevel } from '../src/pill/pill';
describe('RelativeLevel', () => {
  it('fills the waveform with quiet speech on a low-gain microphone', () => {
    const scale = new RelativeLevel();
    // Room at about -50 dBFS (0.17); speech at about -38 dBFS (0.37): the fixed scale gave almost nothing.
    for (let i = 0; i < 20; i += 1) scale.next(0.17);
    const peaks: number[] = [];
    for (let i = 0; i < 30; i += 1) peaks.push(scale.next(i % 3 === 0 ? 0.37 : 0.28));
    expect(Math.max(...peaks)).toBeGreaterThan(0.9);
    expect(barHeight(0.37)).toBeLessThan(0.15);
  });
  it('keeps a silent room flat', () => {
    const scale = new RelativeLevel();
    const out: number[] = [];
    for (let i = 0; i < 50; i += 1) out.push(scale.next(0.17 + (i % 2) * 0.01));
    expect(Math.max(...out.slice(10))).toBeLessThan(0.2);
  });
});

import { staticBars, WAVE_BARS, WAVE_SHAPE } from '../src/pill/pill';
describe('staticBars', () => {
  it('is flat in silence and tallest in the middle when speaking', () => {
    const mid = new Array<number>(WAVE_BARS).fill(0.5);
    expect(staticBars(0, mid).every((h) => h === 0)).toBe(true);
    const loud = staticBars(1, mid);
    expect(loud).toHaveLength(WAVE_BARS);
    expect(loud[5]).toBe(Math.max(...loud));
    expect(loud[0]).toBeCloseTo(loud[10]);
  });
  it('stays between 0 and 1 for any wobble and bad levels', () => {
    for (const w of [0, 1]) {
      const hs = staticBars(1, new Array<number>(WAVE_BARS).fill(w));
      expect(Math.max(...hs)).toBeLessThanOrEqual(1);
      expect(Math.min(...hs)).toBeGreaterThanOrEqual(0);
    }
    expect(staticBars(Number.NaN, []).every((h) => h === 0)).toBe(true);
    expect(WAVE_SHAPE).toHaveLength(WAVE_BARS);
  });
});
