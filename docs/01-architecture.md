# Architecture

## `midi-core`

`midi-core` parses Standard MIDI File bytes with `midly` and flattens matching
note-on/note-off pairs across tracks into `NoteEvent` values. It tracks tempo
meta-events and converts ticks into seconds. SMPTE timing is supported by the
same public model. The crate is pure: no UI, filesystem, clock, threads, or
audio.

## Rune app

`packages/apps/cross/rune` contains the desktop app. `State` owns the parsed
document, source label, playback position, speed, follow mode, loading error,
and theme override. Rune's `poll` callback advances the visual clock.

Rendering is split into:

- `piano_roll` — time/pitch waterfall with octave, black-key-lane, second-grid,
  note, and playhead layers;
- `keyboard` — dynamic-range white/black keys with active channel highlights;
- `controls` — playback, scrubbing, speed, follow and metadata;
- `chrome` — header actions, drag/drop affordance and status footer.

## Loading

Files can enter through four equivalent paths:

1. positional CLI argument ending in `.mid`, `.midi`, or `.rmi`;
2. the native Open dialog;
3. drag-and-drop onto the window;
4. macOS open-with events through Rune's `on_open_files`.
