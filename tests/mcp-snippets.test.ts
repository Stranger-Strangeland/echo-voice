// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// tests/mcp-snippets.test.ts
// Tests the MCP setup snippets and their machine-specific bridge paths.
import { describe, it, expect } from 'vitest';
import { mcpSnippets } from '../src/ui/mcp-snippets';
import type { McpInfo } from '../src/types/mcp';

// CHOICE: Use representative local bridge paths and a 64-character token.
const bridgePath = '/opt/echo-voice/echo-voice-mcp';
const token = 'ab'.repeat(32);

function info(httpOn: boolean, path = bridgePath): McpInfo {
  return {
    on: true,
    httpOn,
    dictionaryAdd: false,
    tidyEdit: false,
    port: 47833,
    token,
    bridgePath: path,
    calls: [],
    locked: [],
  };
}

describe('mcpSnippets', () => {
  it('lists five titled snippets in order with HTTP off', () => {
    const snippets = mcpSnippets(info(false));

    expect(snippets.map((snippet) => snippet.title)).toEqual([
      'Claude Code',
      'Claude Desktop',
      'Codex',
      'Mistral Vibe',
      'VS Code',
    ]);
  });

  it('adds the HTTP address last with its URL and token when HTTP is on', () => {
    const snippets = mcpSnippets(info(true));

    expect(snippets).toHaveLength(6);
    expect(snippets[5].title).toBe('HTTP address');
    expect(snippets[5].text).toContain('http://127.0.0.1:47833/mcp');
    expect(snippets[5].text).toContain(token);
  });

  it('escapes backslashes in a Windows bridge path as JSON does', () => {
    const windowsPath = 'C:\\Program Files\\Echo Voice\\echo-voice-mcp.exe';
    const snippets = mcpSnippets(info(false, windowsPath));
    const escapedPath = JSON.stringify(windowsPath);

    for (const snippet of snippets) {
      expect(snippet.text).toContain(escapedPath);
    }
  });

  it('includes the bridge path in every snippet text', () => {
    const snippets = mcpSnippets(info(false));

    expect(snippets).toHaveLength(5);
    for (const snippet of snippets) {
      expect(snippet.text).toContain(JSON.stringify(bridgePath));
    }
  });
});

// 2026-12-13: the HTTP block once put quote marks around the token inside the string.
import { mcpSnippets as snippetsForHttp } from '../src/ui/mcp-snippets';
import { describe as d2, it as i2, expect as e2 } from 'vitest';
d2('HTTP snippet', () => {
  i2('is valid JSON with a plain Bearer token', () => {
    const info = { httpOn: true, port: 47833, token: 'abc123' } as unknown as Parameters<typeof snippetsForHttp>[0];
    const block = snippetsForHttp(info).find((s) => s.title === 'HTTP address');
    e2(block).toBeDefined();
    const parsed = JSON.parse(block!.text);
    e2(parsed.headers.Authorization).toBe('Bearer abc123');
  });
});
