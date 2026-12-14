// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/types/mcp.ts
// Mirrors the MCP types the Rust core sends to the window as JSON.

/** One MCP tool call, kept in memory only (the last 50). */
export interface McpCall { utc: string; client: string; tool: string }

/** The MCP state the window shows in Settings: switches, port, token, bridge path, recent calls and locked fields. */
export interface McpInfo {
  on: boolean;
  httpOn: boolean;
  dictionaryAdd: boolean;
  tidyEdit: boolean;
  port: number;
  /** The bearer token for the HTTP address; empty unless httpOn. */
  token: string;
  /** The full path of the echo-voice-mcp program on this machine. */
  bridgePath: string;
  /** Newest first. */
  calls: McpCall[];
  /** "mcpOn", "mcpHttpOn", "mcpDictionaryAdd", "mcpTidyEdit" when the policy locks them. */
  locked: string[];
}
