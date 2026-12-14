# Using Echo Voice with AI tools (MCP)

Echo Voice can give AI tools access to your transcripts through MCP (Model Context Protocol), once you turn it on.

## Off until you turn it on

MCP is off when Echo Voice first runs. To turn it on, open Settings > MCP and use its one switch. If your organisation's policy forces MCP off, the switch is locked and says so. While MCP is off, nothing listens and the bridge program refuses to connect.

## The tools

When MCP is on, an AI tool can use these tools:

- `status`: shows whether Echo Voice is ready, listening or working, the model in use, how long transcripts are kept and how many are held.
- `last_transcript`: returns your most recent transcript.
- `list_transcripts`: lists the transcripts still held, newest first.
- `get_transcript`: returns one transcript in full, by its id.
- `wait_for_transcript`: waits for your next finished transcript and returns it.
- `dictionary_list`: lists the words in your dictionary.
- `dictionary_add`: adds a word, with optional heard-as text. It works only if you allow it in Settings > MCP, under "Let MCP add dictionary words".

- `tidy_rules_list`: lists the tidy rules in the order they run, each with its id.
- `tidy_preview`: shows what the tidy rules would do to a text. It saves nothing.
- `tidy_rule_add`, `tidy_rule_update`, `tidy_rule_move` and `tidy_rule_remove`: add, change, move and remove tidy rules. They work only if you allow it in Settings > MCP, under "Let MCP change tidy rules". A connected app may switch any rule on or off and move any rule, but it can change or remove only rules you made or a connected app made, never a starting rule.

Settings > MCP keeps a list of the last 50 tool calls, with the time, the client name and the tool.

## No tool starts the microphone

No tool starts or stops the microphone. Only you can do that, with the hotkey, the tray menu, the window button or the `echo-voice toggle` command. When an AI tool needs new dictation, it asks you to press the hotkey and speak. Then you press the hotkey, say your sentence and press the hotkey again to stop. `wait_for_transcript` waits for your transcript for 120 seconds by default, and up to 600 seconds if the tool asks for longer.

## Setting it up

Settings > MCP shows a ready-to-copy setup block for each tool, with the path to the bridge program for this computer. The bridge program is `echo-voice-mcp`, installed with the app. It talks to the running app, so Echo Voice must be open. If it is not, the tools say "Echo Voice is not running".

Copy the block for your tool:

- **Claude Code:** run the `claude mcp add` line that Settings > MCP shows.
- **Claude Desktop:** add the JSON block to its configuration.
- **Codex:** add the block to its `config.toml` file.
- **Mistral Vibe:** add the block to its `config.toml` file.
- **VS Code:** add the block to `.vscode/mcp.json`.

## The HTTP address

Some clients take only an address, not a program. For these, Echo Voice offers `http://127.0.0.1:47833/mcp`, with a bearer token shown in Settings > MCP. The HTTP address is off unless you turn it on separately. It listens on this computer only, never on the network. When it is on, Settings > MCP shows a setup block with the address and the token already in place.

Clients that run in the cloud, such as Le Chat on the web or the connectors on claude.ai, cannot reach a program on your computer. For these, use copy and paste.

## Copy and paste instead

Where MCP is not allowed, or for cloud clients, copy and paste always works. Dictate, then paste the text into the other app. If the cursor is not in a text field, the paste toast offers Copy, and the main window and tray menu have Copy last. Nothing is lost if MCP is off: you dictate, then paste into Copilot, Outlook or a browser form.
