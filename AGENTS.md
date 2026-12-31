# AGENTS.md — open.midi.visualiser

Open MIDI Visualiser: a native Rust + Rune desktop app that turns Standard MIDI
Files into a scrolling piano-roll visualisation with a live piano keyboard.

## Structure

- `crates/midi-core` — pure SMF parser/model (`midly` in, tempo-resolved notes
  out)
- `packages/apps/cross/rune` — native Rune/rune-kit app
- `assets/midi` — bundled sample MIDI files
- `docs` — product/engineering notes
- `scripts` — local verification helpers

## Commands

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo run -p open-midi-visualiser -- path/to/file.mid
python3 packages/apps/cross/rune/e2e/capture.py --theme both
```

## Conventions

- Rust edition 2024; dependency versions pinned exactly where crates.io is used.
- Rune/rune-kit are git-pinned, following `open.pad`; never replace the UI with
  egui/eframe or a webview.
- `midi-core` stays pure: no filesystem, clock, audio, threads, or UI imports.
- Playback/rendering state belongs in the Rune app; parsing and timing logic
  belongs in `midi-core` with unit tests.
- No AI attribution or co-author trailers in commits; use Conventional Commits.

## Validation

`cargo test --workspace` + clippy `-D warnings` + `cargo fmt --check` green. The
headless Rune capture script should render both light and dark snapshots.
