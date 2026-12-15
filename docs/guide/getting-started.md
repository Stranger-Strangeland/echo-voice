# Getting started

Echo Voice turns your speech into text on your own computer, then hands the text over to wherever you are working.

## What Echo Voice is, and is not

You press a hotkey and speak, and the text appears as you talk. When you finish, the text is pasted at the cursor, offered in a small toast with Copy, Show or Discard, or read by an AI tool through MCP if you turn MCP on. Echo Voice also learns words you keep correcting, and it deletes transcripts after a time you set, up to 30 days.

It is not a meeting recorder, a calendar, a coach, a translator or an AI writing assistant. It has no accounts and no cloud service. It does not rewrite your text with AI: tidying follows rules you can see and change.

## Installing

Echo Voice runs on:

- Windows 11, or Windows 10 version 22H2 (64-bit), with the `.msi` or `.exe` installer.
- macOS 13 or later, on Apple silicon (M1 or later), with the `.dmg`. There is no build for Intel Macs.
- Linux (64-bit), with the `.AppImage`, `.deb` or `.rpm`.

So far only the macOS installer is published. The Windows and Linux installers will follow once Echo Voice has been tested there; until then, build it from source.

The Windows window uses Microsoft's WebView2, which is on most Windows computers. If it is missing, the installer stops and asks you to install the Microsoft Edge WebView2 Runtime, then run the installer again. The installer never downloads anything.

Each installer includes the Whisper Large speech model, so it is about 500 MB and works straight away. Four gigabytes of memory is enough for Whisper Large.

## First run

The first time you open Echo Voice, four screens guide you. You can skip any of them and reach them later from Settings.

1. **Microphone.** Allow access, choose a microphone, and check that the level meter moves when you speak.
2. **Accessibility (macOS only).** Echo Voice needs this to paste, to find text fields, and to learn from corrections in the field it pasted into. Only the corrected words are kept. Without it, every transcript goes to the paste toast.
3. **Try it.** Press Ctrl+Alt+Space, say a sentence, and press it again. The text appears in a box on the page.
4. **More models (optional).** Download a more accurate model or a faster one. Choose Skip to keep Whisper Large.

## The tray or menu bar

Echo Voice lives in the system tray on Windows and Linux, and in the menu bar on macOS. Closing the window leaves it running. To close the app completely, choose Quit from the menu.

The tray menu offers Start listening (or Stop), Paste last, Copy last, Open Echo Voice, Pause learning and Quit.

## The main window

The main window has four tabs.

- **Home** shows your last transcript in an editable box, with Copy. Below it is History, every transcript still kept, newest first. A search box helps you find one.
- **Dictionary** holds the words Echo Voice should spell correctly. Type a word and press Enter. Learned words appear here too.
- **Tidy** holds the rules that tidy each transcript, such as taking out "um" and "uh" and turning spoken "new line" or "full stop" into the real thing. A switch turns tidying off, and a Try it box shows what the rules do.
- **Settings** holds Hotkeys, Microphone, Model, Output, Learning, Storage, MCP, Start at login and About.

## Your speech stays on your computer

Your audio is never saved to disk. It is held in memory while you speak, then dropped. Transcripts stay on your computer for the time you set.

The only internet use is a model download, which starts only when you click Download, and reaches only the sites in the model list. MCP listens on this computer only.
