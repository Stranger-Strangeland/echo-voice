// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// vite.config.ts
// Build and test settings for the Echo Voice window: the three HTML pages, the dev server port and the Vitest set-up.
import { defineConfig } from 'vitest/config';

/** Vite and Vitest configuration for the Echo Voice window and its tests. */
export default defineConfig({
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: {
    target: 'es2022',
    outDir: 'dist',
    rollupOptions: {
      input: { main: 'index.html', pill: 'pill.html', toast: 'toast.html' },
    },
  },
  test: {
    include: ['tests/**/*.test.ts'],
    environment: 'node',
  },
});
