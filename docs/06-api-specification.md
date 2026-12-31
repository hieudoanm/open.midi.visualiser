# API specification

## midi-core public API

### Types

```rust
pub struct NoteEvent { pub track: usize, pub channel: u8, pub key: u8,
    pub velocity: u8, pub start_tick: u64, pub end_tick: u64,
    pub start: f64, pub end: f64 }
impl NoteEvent { pub fn is_active_at(&self, seconds: f64) -> bool }

pub struct MidiDocument { /* fields per 05-data-model */ }
pub struct MidiParseError(pub String)  // Display + std::error::Error
```

### Functions and methods

| signature                                                                    | contract                                                                                                        |
| ---------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| `MidiDocument::parse(bytes, fallback_title) -> Result<Self, MidiParseError>` | the only entry point. Never panics on user input — malformed bytes produce `Err` with a human-readable message. |
| `MidiDocument::active_notes_at(seconds) -> Vec<&NoteEvent>`                  | borrowed views of sounding notes; allocation per call, trivially cheap at file scales.                          |
| `note_name(key: u8) -> String`                                               | `C4` is middle C (key 60, Yamaha convention); sharps for black keys. Total over `0..=127`.                      |
| `is_black_key(key: u8) -> bool`                                              | chromatic-geometry primitive shared by waterfall lanes and keyboard.                                            |
| `format_seconds(seconds: f64) -> String`                                     | `0:03`, `12:47` transport display.                                                                              |

### Purity guarantees

The crate links no filesystem, clock, thread, audio, or UI dependency. `midly`
is its only runtime dependency. Any function in this table is safe to call from
a test harness, a future TUI, or an embedded consumer.

## Application input contracts

### CLI

```text
open-midi-visualiser [path.mid] [--snap out.png --at SECONDS --size WxH --scale N]
```

Positional arguments are filtered by extension (`.mid`/`.midi`/`.rmi`); anything
else is ignored. Snap arguments are Rune's, documented in `07-ui-ux-design.md`
and `09-testing-strategy.md`.

### Keyboard map

| key       | action                 |
| --------- | ---------------------- |
| `space`   | toggle play/pause      |
| `0`       | restart at zero        |
| `f`       | toggle follow/overview |
| `←` / `→` | seek ∓/± five seconds  |

The entire keymap lives in `main.rs::on_key` — one auditable location.

### Environment

| variable                 | effect                                                      |
| ------------------------ | ----------------------------------------------------------- |
| `RUNE_THEME=light\|dark` | force theme, bypassing system resolution — the capture seam |

## State machine

```text
sample ──load_path──▶ document replaced, position=0, playing=true
   │                      load_error=None
   └──load fails──▶ document untouched, load_error=Some(msg)
```

No other transitions exist. Playback booleans and position mutate freely within
a loaded document; loading is the only wholesale state transition.
