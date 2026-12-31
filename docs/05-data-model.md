# Data model

There is no database, no persistence, no user state on disk. The entire data
model is two in-memory structures owned by `midi-core`, plus application state
owned by the Rune shell.

## MidiDocument

```text
MidiDocument
├── title           first non-empty track name, else the file-stem fallback
├── format          "Format0" | "Format1" | "Format2"
├── track_count     number of tracks in the file
├── division_label  "480 PPQN" or "25.00 fps · 80 subframes"
├── duration_ticks  highest tick reached by any event
├── duration        seconds — max(note end, event end, 1.0)
├── notes           sorted by (start_tick, key, track)
├── pitch_min       lowest sounding key (21 when empty)
└── pitch_max       highest sounding key (108 when empty)
```

`duration` is clamped to a minimum of one second so even a single-note file
produces a scrubbable timeline. The pitch defaults of 21–108 (A0–C8) mean a
noteless file renders a complete keyboard rather than an empty strip.

## NoteEvent

```text
NoteEvent
├── track / channel / key / velocity   raw MIDI identity
├── start_tick / end_tick              positions in file ticks
└── start / end                        positions in seconds, tempo-resolved
```

Both representations are retained deliberately. Ticks are the musical truth —
what the file means; seconds are the playback truth — what the clock renders.
Keeping both leaves the model usable for future score display where measures
matter more than milliseconds.

`is_active_at(seconds)` is the single query primitive: half-open interval
`start <= t < end`. Half-openness matters — a note releasing exactly when the
next strikes shows one key lit, never two overlapping.

## Note matching invariants

1. `end_tick >= start_tick + 1` always — zero-length notes cannot exist;
2. overlapping same-key strikes replace the active strike rather than stacking —
   pathological input simplifies instead of exploding;
3. keys still down at end-of-track close at the track's final tick — no note
   ever outlives its file;
4. the sort order `(start_tick, key, track)` is a rendering contract: painters
   sweep in order and break early past the viewport.

## The tempo map

A sorted series of `(tick, microseconds_per_quarter)` pairs seeded with
`(0, 500_000)` — the MIDI default of 120 BPM. Resolution integrates piecewise:

```text
seconds(t) = Σ completed segments (Δticks × µs_per_quarter / ppqn / 10⁶)
           + the partial segment containing t
```

Tempo events are collected across **all** tracks, because the standard allows
the tempo map in any track and it applies globally. Format-2 files — technically
independent parallel sequences — resolve through the merged map anyway;
visualisation is forgiving in a way audio playback would not be. SMPTE files
bypass the map entirely: `seconds = ticks / (fps × subframes)`.

## Application state

```text
State
├── document        immutable once loaded — replaced wholesale, never mutated
├── source_label    display path or "bundled sample · Twinkle…"
├── load_error      last failure text, footer-rendered, cleared on success
├── playing         transport running
├── position        clock seconds — advances by Δt × speed per frame
├── speed           rate multiplier
├── follow          follow vs overview rendering mode
├── last_frame      previous poll timestamp for Δt
└── theme           Light | Dark | System
```

The document is _replaced_, not mutated, on load: there is no incremental edit
path, so there is no invalidation complexity.
