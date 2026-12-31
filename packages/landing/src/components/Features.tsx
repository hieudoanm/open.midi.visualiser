import {
  PiClock,
  PiFileArrowDown,
  PiMusicNotes,
  PiPaintBrush,
  PiPianoKeys,
  PiPlayPause,
} from 'react-icons/pi';
import type { IconType } from 'react-icons';
import Reveal from './Reveal';

interface Feature {
  icon: IconType;
  title: string;
  body: string;
}

const FEATURES: Feature[] = [
  {
    icon: PiFileArrowDown,
    title: 'Every Standard MIDI File',
    body: 'Format 0, 1 and 2 files parsed through midly — .mid, .midi and .rmi. Open from the command line, the file dialog, drag-and-drop, or macOS "open with".',
  },
  {
    icon: PiClock,
    title: 'Tempo-resolved timing',
    body: 'Tempo-change events are folded into a second-based note model, so rubato tracks and mid-piece tempo switches scroll at the speed the composer intended.',
  },
  {
    icon: PiMusicNotes,
    title: 'Scrolling note waterfall',
    body: 'Notes fall as a piano-roll waterfall, colored per channel with velocity-weighted intensity. Dense orchestrations stay legible; sparse melodies stay beautiful.',
  },
  {
    icon: PiPianoKeys,
    title: 'A keyboard that plays along',
    body: 'The dynamic piano keyboard lights every currently sounding key in real time — watch chord voicings and hand positions, not just abstract bars.',
  },
  {
    icon: PiPlayPause,
    title: 'Real playback controls',
    body: 'Play, pause, restart, scrub anywhere in the timeline, change playback speed, and switch between follow and overview modes mid-performance.',
  },
  {
    icon: PiPaintBrush,
    title: 'Light, dark, and verifiable',
    body: 'Light, dark and system themes, plus deterministic headless screenshot capture — the rendering you see in CI is the rendering you get.',
  },
];

export const Features = () => (
  <Reveal duration={0.5}>
    <section id="features" className="bg-base-200 py-16">
      <div className="mx-auto max-w-6xl px-5">
        <div className="mx-auto mb-10 max-w-2xl text-center">
          <h2 className="m-0 text-3xl font-bold tracking-tight text-balance md:text-4xl">
            A visualiser, not a player
          </h2>
          <p className="text-base-content/60 mt-4 text-lg">
            Precise parsing, honest timing, and a native Rust window that stays
            out of the music&apos;s way.
          </p>
        </div>
        <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
          {FEATURES.map((feature) => (
            <article
              key={feature.title}
              className="card border-base-300 bg-base-100 border">
              <div className="card-body p-6">
                <feature.icon className="text-primary h-6 w-6" />
                <h3 className="m-0 mt-2 font-semibold">{feature.title}</h3>
                <p className="text-base-content/60 m-0 text-sm leading-6">
                  {feature.body}
                </p>
              </div>
            </article>
          ))}
        </div>
      </div>
    </section>
  </Reveal>
);
