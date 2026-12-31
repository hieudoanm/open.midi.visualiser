# Features

## File loading

Four equivalent input paths converge on one pipeline (`State::load_path`):

- **CLI argument** — only arguments ending in `.mid`, `.midi`, `.rmi` are
  treated as files; other arguments are ignored rather than erroring, keeping
  the binary safe inside wrapper scripts.
- **Open MIDI… dialog** — native file panel from the header action.
- **Drag-and-drop** — files dropped anywhere in the window load immediately.
- **macOS open-with** — Finder double-click and "Open With" arrive through
  Rune's `on_open_files`.

Every successful load resets the playhead to zero and starts playback — opening
a file is an act of intent to watch it. Failed loads preserve the current
document and report `path: error` in the footer; dragging a corrupt file over a
performance you are watching costs nothing.

## Parsing and timing

- formats 0/1/2 through `midly`;
- note matching per `(channel, key)` with end-of-track closure for hanging notes
  and a minimum 1-tick duration so simultaneous on/off percussion stays visible;
- tempo-change meta-events fold into a piecewise tempo map; positions resolve to
  seconds once, at parse time, so the render loop never re-derives timing;
- SMPTE files divide ticks directly by `fps × subframes` — the same second-based
  model regardless of timing flavor.

## The waterfall

Five draw layers in overprinting order: octave bands, black-key lanes,
second-grid lines, note bars, playhead. Notes are colored per channel with
velocity weighting intensity. Two display modes:

- **follow** — the viewport scrolls to hold the playhead at a fixed fraction of
  the width;
- **overview** — the entire file scales into view and the playhead sweeps across
  it.

The mode is a rendering concern only; the document model does not know it
exists.

## The keyboard

Spans the document's actual `pitch_min..=pitch_max` — a flute solo shows two
octaves rather than 88 keys. White keys are equal-width with black keys overlaid
at chromatic positions; sounding keys fill with their channel color in real
time. Noteless files fall back to the full A0–C8 range.

## Transport

Play/pause (`space`), restart (`0`), follow toggle (`f`), seek ±5s (`←`/`→`),
scrubber, speed selector — duplicated in the control bar for pointer users. The
keymap lives in one `on_key` function, auditable in one place.

## Themes

Light, dark, system. `RUNE_THEME=light|dark` forces a mode from the environment
— the seam the capture pipeline uses. OS appearance changes repaint on the next
frame without restart.

## Headless capture

`--snap <out.png> --at 3 --size 1100x680 --scale 2` renders the view tree
offscreen at second 3 of playback — mid-performance content, retina density, no
windowing permissions required. Driven by
`packages/apps/cross/rune/e2e/capture.py` for both themes.

## Explicit non-features

- no audio synthesis or output device interaction;
- no MIDI editing, recording, or export;
- no network anything — no update checks, telemetry, crash reporting;
- no playlist, library, or file management — the app is a lens, not a shelf.
