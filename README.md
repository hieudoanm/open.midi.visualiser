# Open MIDI Visualiser

A native Rust + Rune desktop app that visualises Standard MIDI Files as a
scrolling piano roll with a live piano keyboard.

The project is adapted from the piano keyboard and _Twinkle Twinkle Little Star_
sequence in `companion.duolingo.com`'s music game, and follows the Rust + Rune
application architecture proven in `open.pad`: a pure core crate, a thin native
UI, exact dependency pins, and headless visual verification.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="packages/apps/cross/rune/screenshots/visualiser-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="packages/apps/cross/rune/screenshots/visualiser-light.png">
  <img alt="Open MIDI Visualiser playing the bundled Twinkle Twinkle Little Star sample" src="packages/apps/cross/rune/screenshots/visualiser-light.png">
</picture>

## Features

- Opens `.mid`, `.midi`, and `.rmi` files from the command line, a native file
  dialog, drag-and-drop, or macOS “open with”.
- Parses format 0/1/2 Standard MIDI Files through `midly`.
- Resolves tempo changes into second-based note timing.
- Vertical falling-note waterfall (Synthesia-style) with channel colors and
  velocity-weighted intensity.
- Full 88-key piano keyboard (A0–C8) that highlights currently sounding notes,
  lane-aligned with the waterfall above.
- Play/pause, restart, scrubbing, playback-speed control, follow/overview modes.
- Bundled sample library: _Twinkle Twinkle Little Star_ (derived from the
  Duolingo music game) plus six public-domain melodies generated with
  `midi-core`'s `gen-samples` — Ode to Joy, Happy Birthday, Mary Had a Little
  Lamb, Für Elise, Minuet in G major, and a three-channel C Major Étude.
- Light/dark/system theme and deterministic headless screenshots.

## Run

```sh
cargo run -p open-midi-visualiser
cargo run -p open-midi-visualiser -- path/to/file.mid
```

Inside the app, use **Open MIDI…** or drop a MIDI file anywhere in the window.
The visualiser is intentionally silent: it visualises note timing and does not
synthesise audio.

### Keyboard shortcuts

| Key       | Action                                       |
| --------- | -------------------------------------------- |
| `space`   | play / pause                                 |
| `0`       | restart                                      |
| `←` / `→` | seek ∓/± 5 seconds                           |
| `f`       | toggle follow-playhead / whole-song overview |

## Develop

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

Headless captures after building:

```sh
python3 packages/apps/cross/rune/e2e/capture.py --theme both
```

Screenshots are written to `packages/apps/cross/rune/e2e/screenshots/` and are
gitignored. To refresh the README images, copy the captures over
`packages/apps/cross/rune/screenshots/visualiser-{light,dark}.png`.

## Architecture

```text
crates/midi-core              pure SMF parser + tempo/note model
packages/apps/cross/rune      Rune/rune-kit desktop app
assets/midi                   bundled sample files
docs                          product and engineering notes
```

`midi-core` owns parsing, tempo maps, note names, and testable timing logic. The
Rune crate owns only state, playback clock advancement, and rendering.
