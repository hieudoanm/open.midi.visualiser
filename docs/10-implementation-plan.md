# Implementation plan

## Milestone 1 — walking skeleton ✓

- workspace layout: `crates/midi-core` + `packages/apps/cross/rune`;
- SMF parsing with note matching and metrical tempo resolution;
- waterfall + keyboard rendering of the bundled sample;
- transport: play/pause/restart/seek.

## Milestone 2 — real files ✓

- the four input paths: CLI, dialog, drag-drop, macOS open-with;
- error surfacing without state destruction;
- dynamic keyboard pitch span;
- follow/overview modes and playback speed.

## Milestone 3 — verification and polish ✓

- light/dark/system themes;
- `--snap` headless capture pipeline for both themes;
- clippy-pedantic cleanliness, formatting gates.

## Milestone 4 — fleet infrastructure ✓

- CI: quality gate, dual-arch macOS DMG packaging, Windows binaries;
- rolling `latest` release with install scripts;
- landing site with branding and GitHub Pages deployment.

## Milestone 5 — depth (candidate future work)

Ordered by value-to-cost, none committed:

1. **track muting/solo** — channel visibility toggles in the waterfall; the
   model already carries channel identity end-to-end;
2. **measure rulers** — tick-domain grid lines (beats/bars) alongside the second
   grid; the dual tick/second model exists precisely for this;
3. **export** — PNG sequence or video capture of a performance; builds on the
   `--snap` machinery;
4. **MIDI-in monitoring** — live input visualisation; a real feature with real
   scope, not a tweak — would need a midi-input crate and reopens the "silent by
   design" boundary discussion;
5. **linux packaging** — the code is portable; the distribution story is not.
