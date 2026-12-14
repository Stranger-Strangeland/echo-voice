# Privacy and storage

Echo Voice keeps your transcripts on your own computer for a time you choose, never keeps your audio, and sends nothing anywhere.

## What is stored and where

| Kept | How long |
|---|---|
| Transcripts: one text file each, plus a second file with the tidied text when the clean-up model is on | The retention time you set. A discarded transcript is deleted at once |
| Your dictionary | Until you delete entries |
| Correction pairs not yet learned | The retention time, and never longer than 30 days |
| Your settings | Always |
| Speech models | Until you delete them. Retention never touches them |

Echo Voice never stores which app the text was pasted into, or the text of a field it watched while learning from your corrections.

Everything sits in the system's usual app folder:

- Windows: `%APPDATA%\Echo Voice`
- macOS: `~/Library/Application Support/Echo Voice`
- Linux: `$XDG_DATA_HOME/echo-voice`, usually `~/.local/share/echo-voice`

Settings > Storage shows the path and opens it.

## Audio is never stored

Your voice is held in memory while Echo Voice listens and transcribes. Once the text is made, the audio is dropped. It is never written to disk.

## How long transcripts are kept

In Settings > Storage, "Keep transcripts for" offers these steps: 1 minute, 5 minutes, 15 minutes, 30 minutes, 1 hour, 2 hours, 4 hours, 8 hours, 12 hours, 1 day, 2 days, 3 days, 7 days, 14 days, 21 days and 30 days. The default is 3 days.

30 days is a hard limit. A settings file edited by hand to say more is read as 30 days.

A transcript is deleted when it is older than the retention time. Echo Voice checks when it starts, every 30 seconds while the retention is under 1 hour, and every 5 minutes otherwise. The latest transcript is also held in memory for the paste hotkey, for as long as the retention allows and no longer.

If you shorten the retention, older transcripts are deleted at once, after one confirmation that says how many.

## Deleting now

Settings > Storage has **Delete all transcripts now**, with one confirmation. In the paste toast, **Discard** deletes that one transcript straight away. You can undo it for 5 seconds.

## Network use

Nothing leaves your computer. The one exception is a model download, and it happens only after you click Download. There is no updater, no telemetry and no crash reporter. Settings > About shows "Network use: none since installed", or the date and host of each model download.

If you turn MCP on, it listens on this computer only.

## A note on SSDs and disk encryption

On an SSD, a deleted file may stay readable to forensic tools until the drive reuses the space. Settings > Storage says so in one line. Full-disk encryption (BitLocker, FileVault or LUKS) is the answer to that, and is your organisation's to provide.
