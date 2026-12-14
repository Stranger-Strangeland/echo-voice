// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// tests/settings-mcp.test.ts
// Tests the words of the MCP switch-on confirmation in src/ui/settings-mcp.ts.
import { describe, it, expect } from 'vitest';
import { MCP_CONFIRM_MESSAGE } from '../src/ui/settings-mcp';

describe('settings-mcp', () => {
  it('the switch-on confirmation says the words go on the network unless the MCP is local only', () => {
    expect(MCP_CONFIRM_MESSAGE).toBe(
      'Understand that your words will be sent on the network via MCP, unless your MCP only connects to a local model.',
    );
  });
});
