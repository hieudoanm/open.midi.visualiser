# Operations

A local-first desktop app has no servers, no incidents, and no on-call.
"Operations" here means the user-facing lifecycle: upgrades, diagnostics, and
recovery.

## Upgrades

There is no auto-updater — deliberately. Updates are a conscious act: re-run
`install.sh`, or download the new DMG and drag-replace. The rolling `latest`
release means the install command is idempotent: running it again next month
fetches whatever is current.

## Diagnostics

The app writes no logs to disk — there is almost nothing to log. The diagnostic
surfaces, in order of usefulness:

1. **the status footer** — load errors with path and reason, live;
2. **the header metadata** — format, division, track count: answers "is this
   file what I think it is" at a glance;
3. **stderr in terminal launches** — panics and Rune toolkit messages when
   launched from a shell.

## Known failure shapes

| symptom                                  | meaning                             | remedy                                                               |
| ---------------------------------------- | ----------------------------------- | -------------------------------------------------------------------- |
| footer shows `path: …`                   | file unreadable or not valid SMF    | re-export from the source DAW; verify the extension matches content  |
| empty keyboard, full range               | file parsed but contains zero notes | the file is empty or uses only non-note channels — inspect elsewhere |
| timing looks uniform despite tempo marks | file uses SMPTE division            | expected — SMPTE files have no tempo semantics                       |
| Gatekeeper warning                       | unsigned ad-hoc build               | right-click → Open once, permanent afterwards                        |

## Data and privacy hygiene

Nothing leaves the machine because nothing is sent anywhere. There is no crash
reporter to disable, no telemetry to audit, no account to delete. Uninstall is
deleting the app; no residual state exists in `~/Library` or elsewhere because
the app writes none.
