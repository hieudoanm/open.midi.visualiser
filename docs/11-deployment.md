# Deployment

## Artifacts

Produced by `scripts/package-app.sh` and CI:

| artifact                                          | contents                                           |
| ------------------------------------------------- | -------------------------------------------------- |
| `open-midi-visualiser-macos-arm64.dmg`            | Apple Silicon app bundle + `/Applications` symlink |
| `open-midi-visualiser-macos-x86_64.dmg`           | Intel app bundle                                   |
| `open-midi-visualiser-windows-{x86_64,arm64}.exe` | portable single-file binaries                      |
| `*.sha256` sidecars                               | checksum verification for every artifact           |

## macOS packaging

`package-app.sh` builds both architectures (`aarch64-apple-darwin`,
`x86_64-apple-darwin`), assembles `OpenMidiVisualiser.app` — binary in
`Contents/MacOS`, `OpenMidiVisualiser.icns` in `Contents/Resources`,
hand-written `Info.plist` — and ad-hoc codesigns before compressing to UDZO DMG.
Ad-hoc signing means Gatekeeper warns on first launch: right-click → Open once.
This is the documented trade of the unsigned-release model; there is no
Developer ID certificate in this project.

## Install paths

- `scripts/install.sh` — curl-install of the latest release DMG, checksum
  verified before mounting;
- `scripts/install-local.sh` — build and install from the working tree;
- manual — download the DMG/exe from the release page directly.

## Release process

`ci-release.yaml` is manual-dispatch with an optional tag input (default
`latest`). It downloads the artifacts of the newest successful `ci-cross-rune`
run — same-sha first, master fallback — deletes any existing release of that
tag, and publishes through `softprops/action-gh-release` with `RELEASE.md` as
the body. The rolling `latest` tag means install URLs are stable even though
contents move.

## CI topology

```text
ci-cross-rune.yaml     push/PR, path-filtered to the app
  ├── app-quality      fmt, clippy, tests           (macos-latest)
  ├── app-build        dual-arch DMG packaging       (macos-latest)
  └── app-build-windows  x86_64 + arm64 binaries     (windows matrix)

ci-landing.yaml        push/PR, path-filtered to the landing
  └── build + deploy   GitHub Pages

ci-release.yaml        manual dispatch
  └── publish          rolling release from ci-cross-rune artifacts
```

All workflows install toolchains exclusively through
`hieudoanm/open.version.manager@master` — no third-party installer actions.
