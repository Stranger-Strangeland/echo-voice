# Assets

This folder holds the Inter font files that Echo Voice, by Ridgelines Research, uses for its text.

## Font files

- `Inter-Variable.woff2`: Inter 4.001 as one variable font, weights 100 to 900, Latin characters (Fontsource's `@fontsource-variable/inter`).
- `Inter-OFL.txt`: its licence, the SIL Open Font Licence 1.1.

One variable font file is used in place of three static ones.

## How they are used

The style sheet `src/ui/styles.css` declares the file with one `@font-face` covering weights 100 to 900, using the relative path `../assets/`. Weights 400 and 500 serve the window's text; 300 serves the wordmark.

## Nothing is loaded from the web

The fonts are read from this folder only. No font is fetched from a web address, because nothing leaves the machine. If a file is missing, the app falls back to the system fonts named in the style sheet.
