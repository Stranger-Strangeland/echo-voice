// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/main.ts
// Loads the styles and opens the main window of Echo Voice.

import './ui/styles.css';
import { byId } from './ui/dom';
import { startApp } from './ui/app';

// CHOICE: this entry script loads as a module, so the page is already parsed; no wait is needed.
startApp(byId('app')).catch((problem: unknown): void => {
  // CHOICE: a failed start shows the core's own sentence in the page, as it is.
  byId('app').textContent = problem instanceof Error ? problem.message : String(problem);
});
