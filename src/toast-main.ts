// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/toast-main.ts
// Starts the paste toast window and connects it to the Rust core.
import './ui/styles.css';
import './toast/toast.css';
import { byId } from './ui/dom';
import { runToast } from './toast/toast';

runToast(byId('toast'));
