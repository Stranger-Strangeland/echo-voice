# Settings

Settings is the third tab of the Echo Voice window, and it holds every choice you can make about how the app listens, hands over text and keeps it.

The sections run in this order: Hotkeys, Microphone, Model, Output, Learning, Storage, MCP, Start at login and About.

## Hotkeys

Every hotkey can be changed here. The defaults on Windows and Linux are Ctrl+Alt+Space to start and stop, and Ctrl+Alt+V to paste the last transcript. On macOS they are ⌃⌥ Space and ⌃⌥ V.

- **Hold time** is a slider from 0.2 to 1.0 seconds, in steps of 0.1. The default is 0.4 s. A tap toggles listening. Holding past the hold time is push-to-talk, and listening stops when you let go.
- **A separate stop key** can be set. The start key then only starts, and the stop key only stops.
- **Clashes.** Two Echo Voice actions cannot share a key. Esc is kept for cancelling a recording. If another app holds a key, Settings says "Another app is using this key. Choose another."
- On Linux with Wayland, the desktop asks you to approve the keys once. If it cannot set them, Settings shows the command `echo-voice toggle` for you to bind yourself.

## Microphone

Settings lists your microphones. The default follows the system's default. The recording pill shows a level meter, so you can see you are being heard. The longest recording is 30 minutes, and you can set it from 1 to 60.

## Model

The model cards, and the optional clean-up model with its Tidy the text switch. See the page on choosing a speech model.

## Output

- **Auto-paste.** When it is off, every transcript goes to the paste toast.
- **Paste method.** Paste is the default. Type it out types the text as keystrokes, for remote desktops that refuse a paste.
- **Restore clipboard.** Puts your earlier clipboard back one second after a paste. It is on by default.
- **Paste toast time.** The toast hides after 20 seconds unless you change it. You can pick from 5 to 60 seconds, or "stay until I choose".
- **Spelling.** Australian (the default), British, or as the model writes it.

## Learning

Turn learning on or off, and choose whether Echo Voice watches the field it pasted into. You can also set how many times a correction is seen before it is learned, from 2 to 5. The default is 2. Pause learning is also in the tray menu.

## Storage

"Keep transcripts for" runs from 1 minute to 30 days, and the default is 3 days. Shortening it asks you to confirm first, and tells you how many transcripts will go. **Delete all transcripts now** also asks once. Storage shows the folder path and opens it. Audio is never stored. A short note explains that a deleted file can stay readable on an SSD until the drive reuses the space.

## MCP, Start at login and About

MCP has its own switch, off at first run. Start at login follows the system's login. About shows the version, the network use, the organisation policy and licences.

## The padlock

If your organisation has fixed a setting, it shows a padlock and "Set by your organisation", and its control is disabled. Under About, Organisation policy lists every key in force and where it came from. IT changes take effect within about 5 minutes, without a restart.
