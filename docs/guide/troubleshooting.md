# When something goes wrong

This page lists the messages Echo Voice can show you and what to do about each one.

## No speech model is installed

The message reads "No speech model is installed. Download or import one in Settings > Model." Whisper Large comes with Echo Voice, so you will see this only if no model is installed. Download a model, or import a file you already have, in Settings > Model.

## No microphone found

The tray icon shows an exclamation mark and the message reads "No microphone found. Choose one in Settings." Open Settings, pick a microphone from the list, then try again. If none is chosen, Echo Voice uses your system's default input.

## Echo Voice needs the Accessibility permission to paste

This appears on macOS when the Accessibility permission has not been given. Without it, every transcript goes to the paste toast, where you can use Copy. The first-run permission screen can be reached again from Settings. In the alpha build, macOS ties permissions to the app's signature, so expect to grant them again after each rebuild.

## Another app is using this key

The message reads "Another app is using this key. Choose another." Pick a different hotkey in Settings > Hotkeys. Two other messages can appear there:

- "This key is already used for <name>." Each Echo Voice hotkey must differ from the others.
- "Esc is kept for cancelling a recording." Choose another key.

## This desktop does not let apps set global keys

On Linux with Wayland, Echo Voice asks the desktop's own shortcut dialog to bind your keys, and you approve them once. If the desktop has no such dialog, Settings > Hotkeys says: "This desktop does not let apps set global keys. Bind the command `echo-voice toggle` in your desktop's keyboard settings." Do that, or use the tray menu.

## The text was not pasted

The paste toast has a heading that says why:

- "Not pasted into a password field". Echo Voice never pastes there.
- "No text field to paste into". Click Copy, then paste yourself.
- "Auto-paste is off". You or your organisation turned it off.
- "This app did not accept the paste". Use Copy in the toast. In a remote desktop that refuses a paste, the Type it out paste method may help.

The transcript is kept in History, and the paste last hotkey still works.

## A download stopped

- "No network. Try again when this computer is online."
- "The download did not match its checksum and was deleted. Try again."
- "Not enough free space: keep at least 2 GB free after the download."
- "Downloads are turned off by your organisation." or "Your organisation does not allow this model." Import a model file instead, if your organisation allows it.
- "This model's download is not ready yet."

A paused download can resume where it left off.

## MCP cannot reach Echo Voice

Your AI tool may say "Echo Voice is not running, or MCP is off in its Settings." Start Echo Voice and turn MCP on in Settings > MCP. MCP is off until you turn it on. If your organisation has turned it off, the switch is locked and shows "Set by your organisation". Copy and paste still work.

## The Windows installer stops

If it asks you to install the Microsoft Edge WebView2 Runtime, install that, then run the installer again. The installer never downloads anything itself.
