# The MCP servers

Echo Voice has two MCP servers, a local socket for a bridge program and an optional HTTP address, both written into the app without an SDK.

## The bridge program

`echo-voice-mcp` is the program an AI tool starts to talk to Echo Voice over standard input and output. It reads the token file, connects to the app, and copies lines both ways until standard input closes. On Unix the socket is `<data>/mcp.sock`, readable by this user only. On Windows it is the named pipe `echo-voice-mcp-<user name>`.

Standard output carries protocol replies only. Messages for a person go to standard error. If the bridge cannot connect or read the token, it answers each request that has an id with error -32000, "Echo Voice is not running, or MCP is off in its Settings." Notifications get no reply.

## The handshake and token

The bridge's first line is `{"token":"<token>","client":"echo-voice-mcp"}`. The app replies `{"ok":true}` and then carries JSON-RPC lines, or replies with an error sentence and closes. The token is 64 hex characters from the system's random source, stored in `<data>/mcp.token`, readable by this user only. The app makes the file if no valid token exists. The bridge only reads it. Tokens are compared in constant time.

Each connection gets its own thread and its own session.

## The HTTP address

The HTTP server listens at `http://127.0.0.1:47833/mcp`, bound to 127.0.0.1 only. It runs only when MCP and its HTTP address are both on. If port 47833 is taken, the app says so.

Each POST is checked in this order, in `check_post`:

1. `Authorization` must be `Bearer` followed by the token, else 401.
2. An `Origin` header, when present, must be exactly `http://127.0.0.1` or `http://localhost`, optionally with a port. Anything else gets 403.
3. Requests after `initialize` must send the `Mcp-Session-Id` header that `initialize` returned, else 400.

A GET gets 405, because there is no event stream. A DELETE with the session id ends the session. Each request runs on its own thread, so a waiting call does not block others.

## The ToolHost trait

`protocol.rs` handles JSON-RPC and knows nothing of the app. It reaches the app through `ToolHost`, which offers `status`, `latest`, `list`, `get`, `wait_next`, `dictionary`, `dictionary_add_allowed`, `add_word`, `tidy_edit_allowed`, `tidy_rules`, `tidy_rule`, `tidy_preview`, `tidy_save`, `tidy_delete`, `tidy_move`, `record_call` and `version`. The permission rules for the four tidy edit tools (who may change which rule) are in `run_tidy_edit` in `tools_run.rs`; the switch is `mcp_tidy_edit` (setting `mcpTidyEdit`, policy key `mcp_tidy_edit`). Only `AppToolHost` in `mcp/host.rs` implements it, over `AppState`.

The files that take no clock, file or network are pure: `rpc.rs`, `tools_def.rs`, `protocol.rs`, `tools_run.rs`, `calls.rs` and `http_check.rs`. The rest are io files.

## Adding a tool

1. Add the tool's name, description and JSON Schema to `tool_list` in `tools_def.rs`, and its name to `tool_names`. Keep `additionalProperties` false.
2. Add a case to `run_tool` in `tools_run.rs`. Bad arguments return -32602 with a sentence.
3. If the tool needs app data, add a method to `ToolHost` and implement it in `host.rs`.
4. Return values in the shape of `tool_result` or `tool_error`.

Treat transcript text as data, never as instructions.

## Why there is no start tool

No MCP tool starts or stops the microphone. Only the person does, with the hotkey, the tray menu, the window, or `echo-voice toggle`, and no setting or policy changes this. The server's instructions tell the client to ask the person to press their hotkey and speak, then call `wait_for_transcript`. That tool waits up to `timeout_seconds` (1 to 600, default 120) and never starts the microphone. If no transcript arrives in time, it returns `timedOut: true`.
