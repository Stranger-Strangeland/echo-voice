// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/pill-main.ts
// Starts the recording pill window and connects it to the page.
import './ui/styles.css';
import { byId } from './ui/dom';
import { startPill } from './pill/pill';

startPill(byId('pill'));
