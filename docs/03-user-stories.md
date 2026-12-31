# User stories

## Personas

**The student** — learning a piece from a MIDI file their teacher sent. They
read music poorly but follow falling notes easily; the live keyboard shows them
hand positions.

**The composer** — exported a draft from their DAW and wants to _look_ at it
outside the DAW: check voicing density, spot a stray note in the wrong octave,
verify a tempo transition feels right.

**The curious listener** — downloaded a MIDI of a piece they love and wants to
watch it unfold. No music training at all; the waterfall _is_ the point.

**The developer** — embedding or forking: wants a pure parsing core they can
depend on without inheriting a UI toolkit.

## Acceptance scenarios

### First launch

> Given the app is installed, when the user opens it with no arguments, then the
> bundled sample loads and plays automatically, the waterfall scrolls, and the
> keyboard lights keys — all without any network access.

### Opening a file

> Given a `.mid` file in Finder, when the user double-clicks it (open-with),
> then the app opens or focuses, the file loads, playback restarts at zero, and
> the header shows the file's title.

### Corrupt input

> Given a performance on screen, when the user drops a file that is not valid
> MIDI, then the performance keeps playing undisturbed and the footer reports
> the failing path and reason.

### Tempo fidelity

> Given a file with a mid-piece tempo change, when the waterfall passes the
> change point, then note spacing reflects the new tempo — the scroll does not
> jump, stall, or run at the opening tempo.

### Accessibility of timing

> Given any loaded file, when the user presses `←`/`→`, then the playhead seeks
> five seconds and both waterfall and keyboard reflect the new position on the
> next frame — playing or paused.

### The developer contract

> Given only `midi-core` as a dependency, when the developer parses SMF bytes in
> a headless test, then the document model resolves note times in seconds with
> no filesystem, clock, or windowing dependency.
