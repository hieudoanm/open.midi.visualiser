# Tech stack

## Rust, edition 2024

Systems-native windowing without a runtime. Exact pins (`=x.y.z`) for every
crates.io dependency: the waterfall you render today is byte-identical to the
one rendered next year. `rust-version` pins the MSRV.

## Rune + rune-kit, git-pinned

The fleet's native UI toolkit — real OS windows, no webview, no JavaScript.
Pinned to an exact rev rather than a version because the toolkit evolves in the
open and the rev is the reproducibility contract. rune-kit carries the
`shell-layout` and `table` features the chrome is built from.

Rune provides the three platform seams this app needs and nothing more:

- the frame `poll` callback that drives the visual clock;
- `on_open_files` for macOS open-with integration;
- `--snap` offscreen rendering for headless verification.

## midly `=0.5`

The parser. Chosen because it is a _parser_ — SMF bytes to structured events,
nothing more. It has no opinion about audio, timing conversion, or sequencing,
which means the tempo-map semantics documented in `05-data-model.md` are owned
by this project rather than inherited as untested library behavior.

Alternatives considered and rejected: `rimd` (unmaintained, loose error
handling), `midi-file` (thin, younger), writing a parser by hand (the SMF format
is simple but running-status edge cases are exactly where hand-rolled parsers
rot — midly has the battle-testing).

## What is deliberately absent

- **no audio stack** — cpal, rodio, symphonia would multiply dependency weight
  for a non-feature;
- **no async runtime** — one thread, one frame loop, no tokio;
- **no serialization framework** — the document model is built once in memory;
  serde would solve a problem the app does not have;
- **no webview** — the entire point of the Rune choice.
