// src/ui/mcp-snippets.ts
// Builds the copyable setup blocks that Settings > MCP shows for each MCP client.

import type { McpInfo } from '../types/mcp';

/** One setup block: its title, the file or place it goes in, and the text to copy. */
export interface Snippet {
  title: string;
  where: string;
  text: string;
}

/** The setup blocks, in order, with the HTTP address block only when the HTTP address is on. */
export function mcpSnippets(info: McpInfo): Snippet[] {
  // Paths and the token are written as JSON strings, so a Windows path's backslashes are escaped.
  const path = JSON.stringify(info.bridgePath);
  const snippets: Snippet[] = [
    {
      title: 'Claude Code',
      where: 'a terminal',
      text: `claude mcp add echo-voice -- ${path}`,
    },
    {
      title: 'Claude Desktop',
      // CHOICE: there is no single file for Claude Desktop and the other JSON clients; the client's own JSON config file is meant.
      where: "Claude Desktop's config file",
      text: `{ "mcpServers": { "echo-voice": { "command": ${path} } } }`,
    },
    {
      title: 'Codex',
      where: '~/.codex/config.toml',
      text: `[mcp_servers.echo-voice]\ncommand = ${path}`,
    },
    {
      title: 'Mistral Vibe',
      // CHECK: confirm the Mistral Vibe config.toml block against Mistral Vibe's own documentation.
      where: 'config.toml',
      text: `[[mcp_servers]]\nname = "echo-voice"\ntransport = "stdio"\ncommand = ${path}`,
    },
    {
      title: 'VS Code',
      where: '.vscode/mcp.json',
      text: `{ "servers": { "echo-voice": { "type": "stdio", "command": ${path} } } }`,
    },
  ];
  if (info.httpOn) {
    snippets.push({
      title: 'HTTP address',
      // CHOICE: the HTTP block has no file; it goes in the client's HTTP server settings.
      where: "the client's HTTP server settings",
      text: `{ "type": "http", "url": "http://127.0.0.1:${info.port}/mcp", "headers": { "Authorization": ${JSON.stringify(`Bearer ${info.token}`)} } }`,
    });
  }
  return snippets;
}
