#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST="$ROOT/target/dist"

cd "$ROOT"

# One DMG per architecture: Apple Silicon (arm64) and Intel (x86_64).
ARCHES=(arm64 x86_64)
triple_for() {
  case "$1" in
    arm64) echo "aarch64-apple-darwin" ;;
    x86_64) echo "x86_64-apple-darwin" ;;
  esac
}

for ARCH in "${ARCHES[@]}"; do
  TRIPLE="$(triple_for "$ARCH")"
  APP="$DIST/stage-$ARCH/OpenMidiVisualiser.app"
  DMG="$DIST/open-midi-visualiser-macos-$ARCH.dmg"

  # rustup on PATH may manage a different RUSTUP_HOME than the cargo/rustc
  # shims dispatch into (notably ovm's ~/.ovm/rustup-home); ovm component add
  # always targets the home the shims use. Fall back to rustup for unmanaged installs.
  if command -v ovm >/dev/null 2>&1; then
    ovm component add --target "$TRIPLE"
  else
    rustup target add "$TRIPLE"
  fi
  cargo build --release -p open-midi-visualiser --target "$TRIPLE"

  rm -rf "$APP" "$DMG" "$DMG.sha256" "$DIST/dmg-staging-$ARCH"
  mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
  cp "$ROOT/target/$TRIPLE/release/open-midi-visualiser" "$APP/Contents/MacOS/OpenMidiVisualiser"
  cp "$ROOT/packages/apps/cross/rune/OpenMidiVisualiser.icns" "$APP/Contents/Resources/OpenMidiVisualiser.icns"
  chmod +x "$APP/Contents/MacOS/OpenMidiVisualiser"

cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleDisplayName</key><string>Open MIDI Visualiser</string>
  <key>CFBundleExecutable</key><string>OpenMidiVisualiser</string>
  <key>CFBundleIdentifier</key><string>com.openmidivisualiser.app</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleIconFile</key><string>OpenMidiVisualiser</string>
  <key>CFBundleName</key><string>Open MIDI Visualiser</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.0.1</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSMinimumSystemVersion</key><string>14.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
PLIST
printf 'APPL????' > "$APP/Contents/PkgInfo"

codesign --force --sign - "$APP"

  # DMG: the app plus an /Applications symlink for drag-install, compressed UDZO.
  STAGING="$DIST/dmg-staging-$ARCH"
  mkdir -p "$STAGING"
  cp -R "$APP" "$STAGING/OpenMidiVisualiser.app"
  ln -sf /Applications "$STAGING/Applications"
  hdiutil create \
    -volname "Open MIDI Visualiser" \
    -srcfolder "$STAGING" \
    -ov -format UDZO \
    "$DMG"
  rm -rf "$STAGING"
  shasum -a 256 "$DMG" | sed "s|$DIST/||" > "$DMG.sha256"

  echo "Wrote $APP"
  echo "Wrote $DMG"
done

# Native-arch .app at the legacy path for install-local.sh
NATIVE_ARCH="$(uname -m)"
[ "$NATIVE_ARCH" = "arm64" ] || NATIVE_ARCH="x86_64"
rm -rf "$DIST/OpenMidiVisualiser.app"
cp -R "$DIST/stage-$NATIVE_ARCH/OpenMidiVisualiser.app" "$DIST/OpenMidiVisualiser.app"
echo "Wrote $DIST/OpenMidiVisualiser.app ($NATIVE_ARCH, for install-local)"
