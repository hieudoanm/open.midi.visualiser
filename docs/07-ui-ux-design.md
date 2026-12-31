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
│ header: title · Open MIDI…             │  chrome
├────────────────────────────────────────┤
│                                        │
│   piano-roll waterfall                 │  5 draw layers
│   octave bands / black-key lanes       │
│   second grid / notes / playhead       │
│                                        │
├────────────────────────────────────────┤
│   live piano keyboard                  │  dynamic pitch span
├────────────────────────────────────────┤
│ transport: play restart scrub speed f  │  controls
├────────────────────────────────────────┤
│ footer: source · errors                │  chrome
└────────────────────────────────────────┘
```

## The waterfall layers

Draw order is a correctness property because later layers overprint:

1. **octave bands** — subtle horizontal stripes per C-to-C octave: pitch
   orientation without a labelled axis;
2. **black-key lanes** — slightly darker rows behind black-key pitches, visually
   continuous with the keyboard below;
3. **second grid** — vertical lines at whole seconds: time orientation;
4. **notes** — bars by pitch (y) and start/end (x), channel-colored,
   velocity-weighted intensity;
5. **playhead** — the now-line, always crispest layer.

## Follow vs overview

Follow mode holds the playhead at a fixed horizontal fraction and scrolls the
world past it — the performing view. Overview scales the whole file into the
viewport and sweeps the playhead — the analysis view. Neither alters the model;
both are pure projections of the same seconds.

## The keyboard

Spans the document's sounding range, not a fixed 88 keys — the keyboard _answers
the file_. White keys equal-width; black keys overlaid at chromatic positions.
Sounding keys fill with their channel color, making chord voicings visible as
color constellations rather than requiring note reading.

## Themes

Light and dark themes plus system-follow. Palette discipline matches the fleet
landing convention: near-monochrome neutrals, accent reserved for
interactive/emphasis elements. Channel colors must remain distinguishable in
both themes — a constraint on the palette, verified by the dual-theme capture.

## Motion discipline

The only continuous motion is the waterfall scroll itself — the content. No
decorative animation: no fades, bounces, or parallax. Transport actions apply on
the very next frame.
