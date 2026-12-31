# packages/apps/cross/rune — the Open MIDI Visualiser app

Single-binary Rust + Rune app: `midi-core` parsing in, playback state and a
rune-kit piano-roll UI out. See the repo-root `AGENTS.md` for workspace
conventions.

## Commands

```sh
cargo run -p open-midi-visualiser              # the app (bundled Twinkle sample)
cargo run -p open-midi-visualiser -- file.mid  # open a MIDI file
cargo test -p open-midi-visualiser             # playback/state unit tests
cargo clippy --all-targets -- -D warnings
python3 e2e/capture.py --theme both            # headless snapshots (build first)
```

## Structure

- `src/main.rs` — `AppSpec` wiring: `poll` advances the playback clock, `on_key`
  shortcuts (space play/pause, `0` restart, `←`/`→` seek ±5 s, `f` follow mode,
  `c` control drawer, `esc` close drawer), macOS open-with via `on_open_files`.
- `src/state.rs` — UI/playback state: document, position, speed, follow mode,
  theme; file loading from argv, drop, and dialog. Parsing itself lives in
  `midi-core`.
- `src/theme.rs` — Linear-inspired palette through rune-kit. Never reintroduce
  egui/eframe or a webview.
- `src/view/` — `mod.rs` full-bleed shell + drop target + overlay wiring,
  `chrome.rs` brand mark, `geometry.rs` shared A0–C8 key geometry (the waterfall
  lanes and the keyboard share x-positions so bars land on their keys),
  `piano_roll.rs` vertical falling-note waterfall canvas, `keyboard.rs`
  full-range piano-keyboard canvas, `controls.rs` the control drawer (transport,
  samples, file open + stats, appearance) — everything non-visualisation lives
  in the drawer overlay, toggled by the floating trigger or `c`, closed with
  `esc` or the backdrop.
- `e2e/capture.py` — headless `--snap` captures into `e2e/screenshots/`
  (gitignored).
- `screenshots/` — committed README images; refresh by copying fresh captures
  over `visualiser-{light,dark}.png`.
- `OpenMidiVisualiser.icns` — app-bundle icon, copied into the `.app` by
  `scripts/package-app.sh`.

## Conventions

- Parsing, tempo maps, and note timing belong in `midi-core` with unit tests —
  this crate owns only playback state and rendering.
- `poll` returns true only when visible state changed; an idle paused window
  draws nothing.
- The visualiser is silent by design — it visualises note timing and does not
  synthesise audio.
- The dock icon only appears when running from the `.app` bundle — a bare
  `cargo run` binary has no bundle, so macOS shows a generic icon. Use
  `./scripts/install-local.sh` or `./scripts/package-app.sh` when the real icon
  matters.
