<img width="400" height="420" alt="header-a1" src="https://github.com/user-attachments/assets/f49f213d-bb52-4264-a275-269248b2d3d2" />

# Echo Voice

*Keep your voice data nice and close.*

by Ridgelines Research

Echo Voice is a desktop app for Windows, macOS and Linux. It turns speech into text on your computer and hands the text over by paste, by a paste toast, by copy, or through MCP. It keeps a dictionary that learns from your corrections, and it deletes transcripts after a time you set.

Echo Voice has been tested on macOS. Windows and Linux support is written but not yet tested; reports are welcome.

Echo Voice is not a meeting recorder, a calendar tool, a coach, or a cloud service. It has no accounts and no translation. It does not rewrite text with AI: tidying is deterministic, using preset rules, and you can add your own rules by hand or through MCP. Adding rules through MCP has been tested; adding them by hand has not yet.

## Local only

Nothing leaves the machine. Echo Voice never writes audio to disk: audio is held in memory while you speak and dropped once the text is made.

The only network use is a model download. That happens only after you click Download, and only from the hosts named in the model list. The MCP servers listen on this computer only, at 127.0.0.1. MCP is off until you turn it on.

Transcripts are kept for at most 30 days. The limit is fixed in the code, and no setting or policy can raise it.

## Installing a release

A macOS installer for Apple silicon is on the Releases page, with its SHA-256 sum. Windows and Linux installers will follow once Echo Voice has been tested there. Until then, build it from source, as Building below explains.

Check the sum before you install. Run `shasum -a 256 <file>` and compare the result with the sum on the Releases page.

The installer is not signed by Apple, so macOS warns you the first time you open Echo Voice:

1. Open Echo Voice once. macOS says it could not verify that Echo Voice is free of malware. Click Done.
2. Open System Settings > Privacy & Security and scroll down to the message about Echo Voice.
3. Click Open Anyway and confirm with your password. You only do this once.
4. Echo Voice needs the Microphone and Accessibility permissions. Grant them when it asks.

## Building

You need Node.js, npm and the Rust toolchain; `docs/dev/compiling.md` lists the rest. Before the first build, put the model files in `src-tauri/resources/models/` and build the MCP bridge, as `docs/dev/compiling.md` explains. Then, from the project folder, run:

```sh
npm install
npm run tauri dev
npm run tauri build
```

`npm run tauri dev` runs the app for development. `npm run tauri build` makes the installers.

## Tests

Run the front-end tests with:

```sh
npm test
```

Run the Rust tests from the `src-tauri` folder with:

```sh
cargo test
```

## Documentation

The guide for people who use Echo Voice, and the pages for developers, are in the `docs/` folder.

## Contributing

Pull requests are not accepted; bug reports and suggestions are welcome as issues. See `CONTRIBUTING.md`.

## Licence

Copyright 2026 Ridgelines Research (https://ridgelines.au).

Echo Voice is free software. You can redistribute it and modify it under the terms of the GNU General Public License, version 3 only (GPL-3.0-only), as published by the Free Software Foundation. The full text is in `LICENSE`.

The licence carries additional terms under its section 7, set out in `NOTICE`. Any copy or modified version you convey must keep the attribution "Echo Voice by Ridgelines Research (https://ridgelines.au)" on its About screen. Modified versions must be marked as different from the original, and the Echo Voice and Ridgelines Research names and logos are not licensed.

Echo Voice comes with no warranty, as sections 15 and 16 of the licence explain.

For use without the GPL's obligations, commercial licences are available from Ridgelines Research: contact@ridgelines.au.
