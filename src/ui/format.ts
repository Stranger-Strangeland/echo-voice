// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/format.ts
// Turns times, lengths, sizes and model words into short plain text for the window.

import type { Fit } from '../types/models';

const DAY_MS = 86400000;
const MINUTE_MS = 60000;

const WEEKDAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

function localParts(ms: number, offsetMinutes: number) {
  const d = new Date(ms + offsetMinutes * MINUTE_MS);
  return {
    year: d.getUTCFullYear(),
    month: d.getUTCMonth(),
    date: d.getUTCDate(),
    hours: d.getUTCHours(),
    minutes: d.getUTCMinutes(),
    day: d.getUTCDay(),
  };
}

function dayKey(year: number, month: number, date: number): number {
  return Math.floor(Date.UTC(year, month, date, 12, 0, 0) / DAY_MS);
}

function twoDigits(n: number): string {
  return n < 10 ? '0' + n : String(n);
}

function timeOf(hours: number, minutes: number): string {
  return twoDigits(hours) + ':' + twoDigits(minutes);
}

/**
 * Format a transcript time in local time: "Today 09:30", "Yesterday 18:02",
 * "Thu 11 Dec 09:30" within six days, else "11 Dec 2026 09:30".
 */
export function formatWhen(ms: number, nowMs: number, offsetMinutes: number): string {
  const then = localParts(ms, offsetMinutes);
  const now = localParts(nowMs, offsetMinutes);
  const diff = dayKey(now.year, now.month, now.date) - dayKey(then.year, then.month, then.date);
  const time = timeOf(then.hours, then.minutes);
  if (diff === 0) {
    return 'Today ' + time;
  }
  if (diff === 1) {
    return 'Yesterday ' + time;
  }
  if (diff >= 2 && diff <= 6) {
    return WEEKDAYS[then.day] + ' ' + then.date + ' ' + MONTHS[then.month] + ' ' + time;
  }
  return then.date + ' ' + MONTHS[then.month] + ' ' + then.year + ' ' + time;
}

/**
 * Format a length in seconds: "0:42", "12:05", or "1:02:03" past an hour.
 */
export function formatLength(seconds: number): string {
  const total = Math.max(0, Math.round(seconds));
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const secs = total % 60;
  if (hours > 0) {
    return hours + ':' + twoDigits(minutes) + ':' + twoDigits(secs);
  }
  return minutes + ':' + twoDigits(secs);
}

/**
 * Format a byte size in words: whole megabytes under a gigabyte, else gigabytes
 * to two decimals with trailing zeros dropped.
 */
export function formatBytes(bytes: number): string {
  const b = Math.max(0, Math.round(bytes));
  if (b < 1000000000) {
    return Math.round(b / 1000000) + ' MB';
  }
  let text = (b / 1000000000).toFixed(2);
  if (text.includes('.')) {
    text = text.replace(/0+$/, '').replace(/\.$/, '');
  }
  return text + ' GB';
}

/**
 * Turn a model fit into plain words: "Fits easily", "Fits, but close other big apps",
 * or "Too big for this computer".
 */
export function fitWords(fit: Fit): string {
  if (fit === 'easy') {
    return 'Fits easily';
  }
  if (fit === 'close') {
    return 'Fits, but close other big apps';
  }
  return 'Too big for this computer';
}

/**
 * Turn a word-error-rate percent into plain words, or say it is not yet measured.
 */
export function werWords(percent: number | null): string {
  if (percent === null) {
    return 'Not yet measured on Australian English';
  }
  const n = Math.max(1, Math.round(percent));
  return 'about ' + n + ' words in 100 wrong on a standard Australian test';
}

/**
 * Cut a line to `max` characters: line breaks become spaces, and a cut line ends
 * with "...".
 */
export function cutLine(text: string, max: number): string {
  const flat = text.replace(/\r?\n/g, ' ');
  if (flat.length <= max) {
    return flat;
  }
  return flat.slice(0, max) + '...';
}
