# Requirements

## Functional requirements

| id    | requirement                                                                                                                                                                         |
| ----- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FR-1  | Parse Standard MIDI Files of formats 0, 1 and 2 from `.mid`, `.midi` and `.rmi` inputs.                                                                                             |
| FR-2  | Reconstruct note events by matching note-on/note-off pairs per `(track, channel, key)`, including running-status velocity-zero note-offs.                                           |
| FR-3  | Resolve note positions from ticks into seconds through the file's tempo map, including mid-file tempo changes; support both metrical (PPQN) and SMPTE timecode division.            |
| FR-4  | Render a scrolling piano-roll waterfall with notes positioned by pitch and time, colored per channel and weighted by velocity.                                                      |
| FR-5  | Render a piano keyboard spanning the document's sounding pitch range, highlighting currently sounding keys in real time.                                                            |
| FR-6  | Provide transport controls: play, pause, restart, scrubbing, playback speed, and follow/overview display modes.                                                                     |
| FR-7  | Load files through four equivalent paths: positional CLI argument, native open dialog, drag-and-drop, and macOS open-with.                                                          |
| FR-8  | Ship a bundled sample library (Twinkle plus six public-domain melodies) so the app never opens empty, works fully offline, and offers varied multi-channel material out of the box. |
| FR-9  | Surface load failures in the status footer without destroying the currently displayed document.                                                                                     |
| FR-10 | Support light, dark and system-follow themes.                                                                                                                                       |
| FR-11 | Render deterministic headless screenshots for visual verification.                                                                                                                  |

## Non-functional requirements

| id    | requirement                                                                                                                                                                        |
| ----- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| NFR-1 | **Local-first**: no network access, accounts, telemetry, or cloud dependency of any kind.                                                                                          |
| NFR-2 | **Silent**: the app never synthesises audio; it is a visualiser, not a player.                                                                                                     |
| NFR-3 | **Purity boundary**: all parsing and timing logic lives in `midi-core` with no filesystem, clock, thread, audio, or UI dependencies, and is unit-testable headless.                |
| NFR-4 | **Native feel**: a real native window via Rune — no webview, no Electron, no egui.                                                                                                 |
| NFR-5 | **Responsiveness**: the waterfall and keyboard must track the playback clock at render rate on ordinary hardware; files of several thousand notes must not degrade frame delivery. |
| NFR-6 | **Portability**: the workspace builds on macOS and Windows; macOS packaging produces signed (ad-hoc) dual-architecture DMGs.                                                       |
| NFR-7 | **Reproducibility**: exact dependency pins (`=` versions) for crates.io dependencies and a git-pinned rev for Rune/rune-kit.                                                       |
| NFR-8 | **Auditability**: the entire data flow — bytes to pixels — must be readable in the source without hidden state.                                                                    |
