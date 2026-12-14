# The dictionary and learning

The dictionary holds the words Echo Voice should get right, such as names and places, and it learns new ones from your corrections.

## Adding a word

Open the Dictionary tab. Type a word in the box at the top and press Enter. Each entry shows the word, where it came from (**you** or **learned**), and how many times it has been used. You can edit or delete an entry.

## Heard-as texts

An entry can have a **heard as** text: what the speech model writes by mistake, such as "woolly moo loo" for Woolloomooloo. It is hidden until you open the entry. Echo Voice replaces each heard-as text with its word, in whole words, ignoring capitals.

## The Australian starter list

The starter list is an optional set of about 300 Australian place names and words that speech models often get wrong, such as Parramatta, Toowoomba, arvo and Centrelink. It is off by default. Click the button in the Dictionary tab to add it.

## Import and export

You can export the dictionary as a plain text file, and import one. Each line is either a word, or `heard as -> word`. On import, blank lines and lines starting with `#` are skipped. Organisation entries are never exported.

## How a word is learned

Echo Voice learns from corrections in two places:

- **The main window.** When you edit the last transcript, Echo Voice compares your edit with the original.
- **The text field it pasted into.** For 60 seconds after a paste, Echo Voice reads the field to find your edit. This is on by default on macOS and Windows. It keeps only the corrected words.

A change counts only when it looks like a mishearing: at most 3 words on each side, sounding or looking alike. So "color tron" changed to "Colortron" counts, but "big" changed to "large" does not.

When the same change is seen a set number of times (2 to 5, set in Settings > Learning), it becomes a dictionary entry. Echo Voice then shows a quiet note, "Learned: Colortron", with an **Undo** button. Undo deletes the entry and stops the same change being learned again.

## Pause learning

**Pause learning** in the tray menu stops Echo Voice learning from corrections. Tick it again to resume. Words you type into the dictionary still work while learning is paused.

## Organisation words

Your organisation may add its own word list. These appear as **organisation** entries. You cannot edit or delete them, and they are not included in an export.

## Australian spelling

In Settings > Output, choose **Australian** (the default), **British**, or **as the model writes it**. Australian and British change US spellings, such as "color" to "colour" and "organize" to "organise". Dictionary words are never changed. This applies to English speech models only.
