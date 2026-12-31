# Open MIDI Visualiser overview

Open MIDI Visualiser is a native desktop MIDI-file visualiser written in Rust
with the Rune UI toolkit. It extracts musical note events from Standard MIDI
Files and presents them as a scrolling piano-roll waterfall above a live piano
keyboard.

The application is deliberately scoped to visualisation. It does not synthesise
or play audio, which keeps the runtime simple and makes the core useful for
accessibility, education, score inspection, and future embedding.

## Origin

Two ideas are adapted from `companion.duolingo.com`'s music ear-training game:

- the white/black piano-key model, including chromatic-key geometry;
- the bundled sample library — _Twinkle Twinkle Little Star_ plus six further
  public-domain melodies.

The native application structure is adapted from `open.pad`:

- a pure, unit-tested core crate;
- a thin Rune/rune-kit app;
- system/light/dark themes;
- headless `--snap` visual verification.
