# UI/UX design

## Design language

A quiet native window in the Linear-inspired tradition the fleet's Rune apps
share: flat surfaces, thin borders, generous spacing, color reserved for
meaning. The music is the content; the chrome disappears.

The window is fixed at 1100×680 by default — wide enough for a legible
waterfall, short enough that the keyboard and transport stay visible without
scrolling.

## Layout

```text
┌────────────────────────────────────────┐
│                             ┌────────┐ │
│   piano-roll waterfall      │☰ controls floating trigger
│   black-key lanes           └────────┘ │
│   octave lines / second grid           │  edge to edge:
│   notes / playhead                     │  owns the window
│                                        │
├────────────────────────────────────────┤
│   live piano keyboard — fixed A0–C8    │  full-width strip
└────────────────────────────────────────┘

control drawer — overlay on the right, dimmed press-to-close backdrop:
  brand + source · playback (play/restart/scrub/speed/follow) · samples ·
  file open + stats · appearance · hints
  toggled by the trigger or `c`, closed with `esc` or the backdrop
```

Everything that is not the visualisation lives in the drawer. The waterfall and
keyboard are the whole window — transport, samples, file metadata and theme are
one keypress away but never compete with the music for space.

## The waterfall layers

Draw order is a correctness property because later layers overprint:

1. **black-key lanes** — slightly darker vertical stripes behind black-key
   pitches, visually continuous with the keyboard below;
2. **octave lines** — vertical hairlines at every C, marking the octave grid
   without a labelled axis;
3. **second grid** — horizontal lines at whole seconds: time orientation;
4. **notes** — bars by pitch (x) and start/end (y), channel-colored,
   velocity-weighted intensity;
5. **playhead** — the now-line, always crispest layer.

## Follow vs overview

The waterfall is vertical, the orientation every falling-note visualiser uses:
pitch runs left-to-right exactly as the keyboard below, and notes fall downward
toward the playhead. A bar's bottom edge is its onset, its top edge its release
— a sounding note straddles the line, its already-played body trailing below.
Follow mode holds the playhead at 82% of the height and scrolls the world
downward past it — the performing view. Overview compresses the whole file into
the viewport and sweeps the playhead down it — the analysis view. Neither alters
the model; both are pure projections of the same seconds.

## The keyboard

Always the full 88-key instrument, A0 through C8, regardless of the loaded
file's span — the keyboard is the fixed instrument every file is read against,
and it shares x-geometry with the waterfall above so a falling bar lands exactly
on the key that will light for it. White keys equal-width; black keys overlaid
at chromatic positions. Sounding keys fill with their channel color, making
chord voicings visible as color constellations rather than requiring note
reading.

## Themes

Light and dark themes plus system-follow. Palette discipline matches the fleet
landing convention: near-monochrome neutrals, accent reserved for
interactive/emphasis elements. Channel colors must remain distinguishable in
both themes — a constraint on the palette, verified by the dual-theme capture.

## Motion discipline

The only continuous motion is the waterfall scroll itself — the content. No
decorative animation: no fades, bounces, or parallax. Transport actions apply on
the very next frame.
