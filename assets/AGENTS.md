# assets/ — branding and bundled media

Canonical branding sources, generated rasters, and the MIDI files embedded in
the app. See the repo-root `AGENTS.md` for workspace conventions.

## Structure

- `branding/svg/` — canonical hand-editable sources: `logo.svg` (app/brand
  mark), `square.svg` (square icon), `favicon.svg`, `og.svg` (1200×630 social
  card). **Edit these, never the PNGs.**
- `branding/png/` — generated rasters of the same names, produced by
  `svg-to-png.sh`. Regenerate after any SVG edit; never hand-edit.
- `midi/twinkle-twinkle.mid` — the bundled sample, derived from the Twinkle
  Twinkle Little Star sequence in `companion.duolingo.com`'s music game.
  Embedded into the binary via `include_bytes!` in
  `packages/apps/cross/rune/src/state.rs` — the path is relative to that crate,
  so moving files here is a compile error, not a runtime one.

## Commands

```sh
assets/svg-to-png.sh     # every assets/**/svg/*.svg -> sibling png/ (parallel, rsvg-convert)
assets/sync-assets.sh    # branding svg -> packages/landing/public/ + favicon.ico (needs magick)
```

Both scripts require `rsvg-convert` (`brew install librsvg`); `sync-assets.sh`
additionally uses ImageMagick for `favicon.ico` and is a no-op when
`packages/landing/public` does not exist.

## Conventions

- The app icon (`OpenMidiVisualiser.icns`) and the committed README screenshots
  do **not** live here — they are colocated with the app in
  `packages/apps/cross/rune/`. See its `AGENTS.md`.
- Generated files (everything under `png/`, everything synced into
  `packages/landing/public/`) are outputs — always regenerate from the SVG
  sources rather than editing them directly.
- New sample MIDI files go in `midi/` and must stay small enough to embed in the
  binary; parsing correctness for any new sample is enforced by the unit tests
  in `packages/apps/cross/rune/src/state.rs` and `crates/midi-core`.
