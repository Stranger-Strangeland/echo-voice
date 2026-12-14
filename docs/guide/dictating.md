# Dictating

Echo Voice turns your speech into text on your own computer, shows it as you speak, and then hands the finished text over.

## Start and stop

Press the start key to begin listening. By default it is Ctrl+Alt+Space on Windows and Linux, and ⌃⌥ Space on macOS. Press it again to stop, and the text is finished. You can change the key in Settings > Hotkeys. If you set a separate stop key, the start key only starts, and the stop key only stops.

## Tap or hold

One key works two ways, and you do not choose a mode:

- A tap starts listening. The next tap stops it.
- Hold the key past the hold time, then let go. Listening stops when you let go. This is push to talk.

The hold time is a slider in Settings > Hotkeys, from 0.2 to 1.0 seconds in steps of 0.1. The default is 0.4 s. Listening starts when you press the key either way, so nothing you say during the hold is lost. The hold time only decides whether letting go stops listening.

## The pill and the live text

While you listen, a small pill appears at the bottom centre of the screen. It shows a level meter, the live text (the last two lines), and the time. Each phrase appears about 0.5 to 1.5 seconds after you pause. The pill never takes the keyboard focus, so the text still lands where you were typing. If you say nothing, the pill says "Nothing heard", and no transcript is made.

## Cancel with Esc

While listening, press Esc to cancel. The audio and text are dropped, and nothing is kept.

## Where the text goes

When you stop, Echo Voice checks which part of the screen has the keyboard focus:

- In an editable text field, the text is pasted there at once.
- In a password or other secure field, nothing is pasted, and the paste toast opens.
- Anywhere else, or if Echo Voice cannot tell, the paste toast opens.

If auto-paste is off in Settings, every transcript goes to the toast.

### The paste toast

The toast is a small card showing the start of your text. It does not take the keyboard focus until you click it. It has three buttons:

- **Copy** copies the whole text and closes.
- **Show** opens the full text, where you can scroll, select and edit it. **Copy selection** copies only what you have selected, and **Copy all** copies everything.
- **Discard** deletes the transcript, including its History entry. **Undo** is available for 5 seconds.

If you do nothing, the toast hides after 20 seconds by default. You can change this in Settings. The transcript stays in History, and the paste-last hotkey still pastes it.

## Paste the last transcript

Press the paste-last hotkey to paste your most recent transcript at the cursor. Its default is Ctrl+Alt+V on Windows and Linux, and ⌃⌥ V on macOS.
