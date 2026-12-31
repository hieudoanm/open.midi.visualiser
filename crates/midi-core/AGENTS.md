# crates/midi-core — pure MIDI parsing and timing

`midly` bytes in, tempo-resolved note model out. No filesystem, clock, audio,
threads, or UI imports — the purity boundary is the testing strategy (see
`docs/09-testing-strategy.md`).

## Layout

- `src/lib.rs` — `MidiDocument`, `NoteEvent`, tempo-map integration, note on/off
  pairing, `note_name` / `is_black_key` / `format_seconds` helpers.
- `src/bin/gen-samples.rs` — dev binary generating the bundled sample library
  into `assets/midi/`: public-domain melodies encoded by hand as beat positions,
  written with midly, each round-tripped through `MidiDocument::parse` before it
  lands on disk. Regenerate rather than hand-edit sample files:
  `cargo run -p midi-core --bin gen-samples` from the repo root.

## Conventions

- Timing math changes need unit tests — the tempo-map and note-matching
  invariants in `docs/05-data-model.md` are the contract.
- New samples belong in the generator (hand-encoded, public domain only), never
  as binary drops whose provenance can't be verified.
