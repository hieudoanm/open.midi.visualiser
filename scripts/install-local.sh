#!/usr/bin/env bash
# Build Open MIDI Visualiser from source and install into /Applications (or ~/Applications).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$ROOT/scripts/package-app.sh"

DEST="/Applications"
if [ ! -w "$DEST" ]; then
  DEST="$HOME/Applications"
  mkdir -p "$DEST"
fi
rm -rf "$DEST/OpenMidiVisualiser.app"
cp -R "$ROOT/target/dist/OpenMidiVisualiser.app" "$DEST/OpenMidiVisualiser.app"
xattr -dr com.apple.quarantine "$DEST/OpenMidiVisualiser.app" 2>/dev/null || true
echo "Installed $DEST/OpenMidiVisualiser.app"
