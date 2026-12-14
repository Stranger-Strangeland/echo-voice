// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/api/mcp.ts
// Calls the Rust core for the MCP settings: whether it is on, its switches, and a new token.

import { invoke } from '@tauri-apps/api/core';
import type { McpInfo } from '../types/mcp';

/**
 * Reads the MCP state: the switches, the port, the token, the bridge's path, the last calls and the locked fields.
 */
export function getMcp(): Promise<McpInfo> {
  return invoke<McpInfo>('get_mcp');
}

/**
 * Turns MCP, its HTTP address, adding dictionary words and changing tidy rules on or off, and returns the new state.
 */
export function setMcp(on: boolean, httpOn: boolean, dictionaryAdd: boolean, tidyEdit: boolean): Promise<McpInfo> {
  return invoke<McpInfo>('set_mcp', { on, httpOn, dictionaryAdd, tidyEdit });
}

/**
 * Makes a new bearer token for the HTTP address and returns the new state.
 */
export function newMcpToken(): Promise<McpInfo> {
  return invoke<McpInfo>('new_mcp_token');
}
