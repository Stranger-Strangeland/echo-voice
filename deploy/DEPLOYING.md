# Deploying Echo Voice

This page is for IT staff: installing Echo Voice, fixing its settings, adding models and words ahead of time, and its network use.

## Installing

The installers are `.msi` (for IT) and `.exe` on Windows 11 and Windows 10 22H2, `.dmg` on macOS 13 and later, and `.AppImage`, `.deb` and `.rpm` on Linux. Each carries Whisper Large, so it is about 500 MB. So far only the macOS installer is published, for Apple silicon; there is no Intel build. The Windows and Linux installers will follow once Echo Voice has been tested there.

On Windows, a silent install is:

```
msiexec /i "Echo Voice.msi" /qn
```

The window uses Microsoft's WebView2, so it must be on the machine first. The installer downloads nothing. If WebView2 is missing, it stops and tells the person to install it and run the installer again.

## Policy

Echo Voice reads organisation policy from these places, in this order:

| System | Sources |
|---|---|
| Windows | Registry key `HKLM\Software\Policies\Ridgelines Research\Echo Voice`, then `%ProgramData%\Echo Voice\policy.json` |
| macOS | Managed preferences for `au.ridgelines.echo-voice`, then `/Library/Application Support/Echo Voice/policy.json` |
| Linux | `/etc/echo-voice/policy.json` |

Every key is optional. A key you leave out is left to the person. When two sources set the same key, the stricter value wins. A bad value is read as its strictest value. A source that cannot be read is reported in Settings > About and locks nothing. Policy is read at start and every 5 minutes, so a change needs no restart.
The templates in this folder are `windows/echo-voice.admx` with `windows/en-US/echo-voice.adml` (Group Policy or Intune), `macos/au.ridgelines.echo-voice.mobileconfig` (any MDM) and `policy.sample.json`.

## The keys

| Key | Values | Effect |
|---|---|---|
| `mcp` | `off`, `allowed` | `off` locks MCP off: no socket, no HTTP, the bridge refuses |
| `mcp_http` | `off`, `allowed` | `off` keeps the HTTP address off; stdio may still be allowed |
| `mcp_dictionary_add` | `off`, `allowed` | `off` removes `dictionary_add` |
| `mcp_tidy_edit` | `off`, `allowed` | `off` removes the four tools that add, change, move and remove tidy rules; the two that read them stay |
| `max_retention` | minutes, 1 to 43,200 | Caps the retention list. Cannot raise the 30-day limit |
| `default_retention` | minutes | The retention a new user starts with, within the cap |
| `auto_paste` | `off`, `allowed` | `off` sends every transcript to the paste toast |
| `learn_from_other_apps` | `off`, `allowed` | `off` turns off the watch window |
| `learning` | `off`, `allowed` | `off` turns off learning altogether; typed dictionary words still work |
| `model_download` | `off`, `allowed` | `off` hides Download; Import and the model folder still work |
| `models_allowed` | a list of model ids | Only these may be used or installed. Whisper Large is always allowed unless the list leaves it out and another allowed model is installed |
| `cleanup_model` | `off`, `allowed` | `off` switches the tidy rules off (the key keeps the name of the removed clean-up model) |
| `model_folder` | a path | Where pre-installed models are found |
| `dictionary_file` | a path | An organisation word list, added to every user's dictionary |

## Pre-installing models

Set `model_folder` and put each model's files at `<model_folder>/<id>/<file>`. For example, Whisper Large is `whisper-large-v3-turbo/whisper-large-v3-turbo-Q4_K_M.gguf`. The app also finds a file placed directly at `<model_folder>/<file>`. It never offers a download for a model it finds there. Whisper Large already ships with the app, so a new install works with no download at all.

## An organisation word list

Set `dictionary_file` to a text file. It is read only. Its words are added to every user's dictionary, such as product, client and place names. They show as organisation entries, which the person cannot delete. The format is one entry per line:

- A line starting with `#`, and blank lines, are skipped.
- `heard as -> word` gives a word and what a model may write by mistake.
- Any other line is a word.

## Nothing leaves the machine

Speech and text stay on the computer. The only network use is a model download that a person starts with a click, to the hosts named in the app, and `model_download` set to `off` stops even that. MCP listens on this computer only: the HTTP address binds to `127.0.0.1`, and it is off unless turned on separately.