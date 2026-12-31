# scripts

Helper scripts for `open.midi.visualiser`. Run from the repository root unless
noted otherwise.

## `install-local.sh`

Build Open MIDI Visualiser from source and install into /Applications (or
~/Applications).

## `install.sh`

Download and install the prebuilt artifacts from the latest GitHub Release
(`curl | sh`-style installer).

## `package-app.sh`

Package the Open MIDI Visualiser app bundles into per-architecture DMGs (arm64
and x86_64) under `target/dist`.

## `release.sh`

Package Open MIDI Visualiser and publish a GitHub release with checksums.

## `render-tray-icons.swift`

Render an SF Symbol into raw RGBA bytes for embedding as a tray template icon.
