# Testing strategy

## The purity boundary is the strategy

The architecture's testability bet: everything intricate — note matching, tempo
integration, SMPTE conversion, boundary pitch math — lives in `midi-core`, where
a test needs nothing but bytes. Everything visual lives in the Rune shell, where
correctness means "renders the model faithfully" and is verified by capture
rather than assertion.

## Layers

**1. midi-core unit tests** — the deepest layer:

- synthetic SMF byte streams built in-test: single notes, overlapping strikes,
  hanging notes at end-of-track, simultaneous on/off percussion;
- tempo maps: constant tempo, single mid-file change, multiple changes, tempo in
  non-first tracks;
- SMPTE division math vs metrical math;
- boundary utilities: `note_name` at keys 0/60/127, `is_black_key` across
  octaves, `format_seconds` at minute/hour rollover;
- the bundled sample itself — `State::sample` panics if it does not parse, so
  the tests keep the panic impossible.

**2. compile-time sample verification** — the sample is `include_bytes!`'d; a
malformed sample is a compile-coupled test failure, never a runtime surprise.

**3. headless visual captures** — `capture.py` renders both themes at second 3
of playback. These are _inspection artifacts_, not goldens: gitignored, diffed
locally when visual behavior changes. Their value is determinism — same binary,
same bytes out — not pass/fail automation.

**4. quality gates** — `cargo fmt --check`, `clippy --all-targets -D warnings`
with pedantic lints enabled per-crate, `cargo test --workspace`. CI mirrors this
in `ci-cross-rune.yaml` on every push touching the app.

## What is not tested and why

- **Rune's own rendering** — the toolkit's responsibility, verified upstream;
- **pixel-perfect layout** — golden-image testing across OS/font rendering
  differences costs more than it catches for a single-developer project;
  captures cover gross regression instead;
- **the four input paths end-to-end** — they converge on one `load_path`, which
  is unit-testable; the platform glue (`on_open_files`) is thin enough to verify
  by hand per release.

## Coverage posture

`midi-core` is the coverage priority — parsing correctness is the product's
correctness. The Rune shell is deliberately thin enough that line coverage there
measures wiring, not logic.
