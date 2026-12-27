# OctaSine

A WCLAP port of [OctaSine](https://github.com/greatest-ape/OctaSine) 0.9.1 by Joakim Frostegård (AGPL-3.0). It is not an official build.

Build: `scripts/build-port.sh ../octasine` in `circuit-forge`.

The original comes without sounds: its bank is 128 times the same sine. The first 20 patches here are **our own**, made for this port and not by OctaSine's author.
They are in `wclap/src/patches.rs`, under OctaSine's licence. The other 108 are as in the original.

## What works

Tried by script in the kit's test page, in Chromium, WebKit and Firefox: knobs, envelopes, both themes, values as text, choosing, renaming and clearing patches, the bank, saving
and opening patches and banks (`.fxp`, `.fxb`, also in capital letters, several at once, names with accents and of 140 characters), empty, cut and wrong files, states loaded with a menu, a
question or a dialog open and with a knob held, reopening, and all that while the audio is suspended.

The sound was compared with the original built natively for the same scalar code: 150 random settings with notes, to the bit. The module against the native build: 39 of 40, also to the bit;
the last one has a white noise wave, which starts anywhere. Parameters, their ids and texts, and the original's state are the same, and states go both ways.

## What was changed

- The editor is in the page, with iced on WebGL 2. Dialogs for files, names and values are the page's instead of the system's.
- Notes end with a reset, controllers 120 and 123, a choke, and a note off for all keys. In the original they went on.
- In mono mode each key reports the end of its own note. A change between poly and mono reports the ends, too.
- Events are taken when they are due or late. The original could hold back all later notes behind a late one.
- The audio thread has no locks, no log and no memory of its own to ask for. What the host has to know on the main thread is told there.
- Values from states and hosts have to be finite and are limited to 0 to 1, tempos have to be sensible. A result that isn't a number is silence.
- Text that isn't a value is refused. There is no log file. The settings, only the theme, are in a folder that the host keeps for the plugin.
- The arrow of the menus and the tick of the boxes are drawn anew: iced's font for them doesn't name a licence.

## Good to know

- As in the original there can be a click if a quieter note follows a louder one
  ([issue 205](https://github.com/greatest-ape/OctaSine/issues/205)), and the output is limited to 10 (+20 dB) only.
- WebAssembly gets the code that computes one sample at a time, not the faster one for Intel's SSE2 and AVX. Measured on an Apple computer with the first patch: 16 voices take 10 to 14 % of a core, 64 about 40 to 53 %
  and 128, the most there are, 80 to 100 %: too much for a live host.
