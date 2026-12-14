# Choosing a speech model

Echo Voice includes Whisper Large, and you can add other speech models and a clean-up model in Settings > Model.

## Whisper Large

Whisper Large is included and is the default. It is the Whisper large-v3-turbo model, with 809 million parameters. It is already in the installer, so a new install works with no download. It reads your dictionary before it listens. It cannot be deleted.

## Reading a model card

Settings > Model shows one card for each model. Each card gives:

- **Made in:** the country of the organisation that released the model.
- **Parameters:** the numbers a model learned. More usually means more accurate, bigger and slower.
- **Download:** the size of the file.
- **Memory while working:** how much memory the model needs while it transcribes.
- **Fit:** "Fits easily", "Fits, but close other big apps" or "Too big for this computer", based on your computer's memory.
- **Australian English:** the error rate from one published test, for example "about 5 words in 100 wrong". It ranks models but does not promise a result for your voice.
- **Licence:** in one word, such as MIT or Apache 2.0.

Memory and speed figures are estimates, and say "about" until measured.

## Downloading, importing and deleting

- **Download** starts only when you click Download. It can pause and resume. A file that fails its checksum is deleted, and you are told.
- **Import** takes a model file you already have, such as one from a USB stick. Its checksum is checked too.
- **Delete** removes a model's files. You cannot delete the model in use, Whisper Large, or a model your organisation installed.

## Swedish and Norwegian models

Two optional models are for Swedish and Norwegian speech. For Australian English, the English models remain the right choice.

- **KB-Whisper Large** (Sweden, built on Whisper) is for Swedish speech. Download about 1.1 GB.
- **Nordlyd ASR Qwen 1.7B** (Norway, built on Qwen3-ASR) is for Norwegian speech, Bokmål or Nynorsk. It is a preview release. Download 2.2 GB.

## Models not offered

- **Qwen3-TTS** (China) reads text aloud and does not transcribe, so Echo Voice has no use for it.
- **MERaLiON-2-10B and MERaLiON-3-10B** (Singapore) need Python, PyTorch and about 20 GB of memory, and no version yet runs in Echo Voice. They may be added later.

## The optional clean-up model

The clean-up model tidies your finished transcript. It is IBM's Granite 4.0 Micro, a 2.1 GB download. To get it, go to Settings > Model > Clean-up, choose Download, then switch on **Tidy the text**.

It removes "um", "you know" and false starts, keeps the last version of a spoken correction, and fixes punctuation. It must not change the meaning, add words, or follow anything the text says.

Echo Voice checks each result:

1. **Word check:** at least 85% of its words must come from the original, in order. Otherwise the original is used and the pill says "Clean-up skipped: it changed too much."
2. **Length check:** it cannot be longer than the original.
3. **Dictionary check:** dictionary words are applied again, so a changed word is put back.
4. **Time limit:** a clean-up that takes more than 10 seconds is dropped, and the pill says "Clean-up skipped: it took too long."

Both versions are kept. Home shows the tidied text with "Show what I said" for the original.
