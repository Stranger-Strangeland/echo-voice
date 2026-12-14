// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/header-art.ts
// Echo Voice's ribbon (maintainer, 2026-12-14): a twisting ribbon of fine dotted lines in pine, mint and
// white, with the recording point (Ridgelines gold) in the middle. Drawn on a canvas at the screen's own resolution, so the
// dots stay round and fine. The window's header, the app icon and the tray icons all draw it from here.
//
// AFTER A CHANGE HERE, the icon and tray icons in src-tauri/icons/ need redrawing; `npx tauri icon` makes a new set from a 1024 px PNG.

export const ART_W = 360;
export const ART_H = 300;

type Rgb = [number, number, number];

const STOPS: [number, Rgb][] = (
  [[0, '#123322'], [0.22, '#2e7d4f'], [0.45, '#3a9a5b'], [0.66, '#6fcf8a'],
    [0.82, '#a3e6b4'], [0.93, '#c0c8d4'], [1, '#ffffff']] as [number, string][]
).map(([f, h]) => [f, [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16)) as Rgb]);

function tone(f: number): Rgb {
  const g = Math.max(0, Math.min(1, f));
  for (let i = 1; i < STOPS.length; i++) {
    const [b, cb] = STOPS[i];
    if (g <= b) {
      const [a, ca] = STOPS[i - 1];
      const t = b === a ? 0 : (g - a) / (b - a);
      return ca.map((x, k) => x + (cb[k] - x) * t) as Rgb;
    }
  }
  return STOPS[STOPS.length - 1][1];
}

function rgba(c: Rgb, a: number): string {
  return `rgba(${c[0] | 0},${c[1] | 0},${c[2] | 0},${Math.max(0, Math.min(1, a)).toFixed(3)})`;
}

/** The recording point (maintainer, 2026-12-14: yellow-orange, not red): a gold disc with a small silver centre in a warm glow fading to Ridgelines red. */
export function ember(ctx: CanvasRenderingContext2D, x: number, y: number, r: number, glow = 6): void {
  ctx.save();
  ctx.globalCompositeOperation = 'source-over';
  const halo = ctx.createRadialGradient(x, y, 0, x, y, r * glow);
  halo.addColorStop(0, 'rgba(245,166,35,0.75)');
  halo.addColorStop(0.35, 'rgba(240,138,36,0.30)');
  halo.addColorStop(1, 'rgba(239,60,51,0)');
  ctx.fillStyle = halo;
  ctx.beginPath();
  ctx.arc(x, y, r * glow, 0, Math.PI * 2);
  ctx.fill();
  ctx.fillStyle = '#f5a623';
  ctx.beginPath();
  ctx.arc(x, y, r, 0, Math.PI * 2);
  ctx.fill();
  ctx.fillStyle = '#d7dde3';
  ctx.beginPath();
  ctx.arc(x, y, r * 0.47, 0, Math.PI * 2);
  ctx.fill();
  ctx.restore();
}

export interface RibbonOptions {
  /** Dotted lines across the ribbon. */
  lines: number;
  /** Dots along each line. */
  dots: number;
  /** Multiplies every dot's radius (the icon uses larger dots so it reads at small sizes). */
  dotScale: number;
  /** The Ember point's radius, in the 360 x 300 design space. */
  emberRadius: number;
  /** The Ember glow's reach, as a multiple of its radius. */
  emberGlow: number;
}

export const HEADER_RIBBON: RibbonOptions = { lines: 42, dots: 170, dotScale: 1, emberRadius: 3.6, emberGlow: 6 };

export interface RibbonPoint { x: number; y: number; front: number; env: number; crest: number }

/** A point on the ribbon in the 360 x 300 design space: t runs along it (0 to 1), v across it (-1 to 1).
 *  `front` is how near the viewer that point of the twist is (0 to 1). */
function spineAt(t: number): number {
  return 40 * Math.sin(t * 5.4 + 0.3) + 15 * Math.sin(t * 11.5 + 2.1);
}

/** The ribbon is lifted so the middle of its middle line (t 0.5, v 0), where the Ember point sits, is the
 *  middle of the picture (maintainer, 2026-12-14: "dead centre on the waveform"). */
const LIFT = spineAt(0.5);

export function ribbonPoint(t: number, v: number): RibbonPoint {
  const env = Math.pow(Math.sin(Math.PI * t), 0.75);
  const spine = spineAt(t) - LIFT;
  const theta = t * 4.6 + 0.5;
  const w = 20 + 66 * env;
  const front = (v * Math.sin(theta) + 1) / 2;
  return {
    x: 4 + 352 * t + v * 7 * Math.sin(theta),
    y: ART_H / 2 + spine * env + v * w * Math.cos(theta),
    front,
    env,
    crest: Math.max(0, 1 - Math.abs(t - 0.6) * 2.6),
  };
}

/** Draws the ribbon in the 360 x 300 design space, the Ember point dead centre on it. */
export function drawRibbon(ctx: CanvasRenderingContext2D, o: RibbonOptions = HEADER_RIBBON): void {
  ctx.save();
  ctx.globalCompositeOperation = 'lighter';
  for (let i = 0; i < o.lines; i++) {
    const v = (i / (o.lines - 1)) * 2 - 1;
    for (let j = 0; j < o.dots; j++) {
      const p = ribbonPoint(j / (o.dots - 1), v);
      const r = (0.3 + 0.95 * p.front * (0.35 + 0.65 * p.env)) * o.dotScale;
      const a = (0.14 + 0.86 * p.front) * (0.2 + 0.8 * p.env);
      ctx.fillStyle = rgba(tone(0.18 + 0.52 * p.front + 0.32 * p.crest * p.front), a);
      ctx.beginPath();
      ctx.arc(p.x, p.y, r, 0, Math.PI * 2);
      ctx.fill();
    }
  }
  ctx.restore();
  ember(ctx, ART_W / 2, ART_H / 2, o.emberRadius, o.emberGlow);
}

/** Sizes a canvas for the screen (its CSS size stays 360 x 300 or less) and draws the header ribbon on it. */
export function paintHeaderArt(canvas: HTMLCanvasElement, scale = window.devicePixelRatio || 1): void {
  canvas.width = Math.round(ART_W * scale);
  canvas.height = Math.round(ART_H * scale);
  const ctx = canvas.getContext('2d');
  if (ctx === null) return;
  ctx.setTransform(scale, 0, 0, scale, 0, 0);
  ctx.clearRect(0, 0, ART_W, ART_H);
  drawRibbon(ctx);
}
