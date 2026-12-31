import { PiArrowRight, PiCheck } from 'react-icons/pi';
import { GITHUB } from '@/lib/links';
import Reveal from './Reveal';

const STEPS = [
  'SMF bytes stream into midly — a pure Rust parser with no audio, clock, or filesystem entanglement.',
  'Note-on/note-off pairs are matched per channel and key, while tempo-change meta events build a tempo map of the whole file.',
  'Tick positions resolve through the tempo map into seconds — the single source of truth for everything the UI draws.',
  'The Rune app advances a playback clock and renders the waterfall plus keyboard from that pure model — no parsing logic in the UI layer.',
  'Headless capture renders the same frames off-screen, so visual regressions are diffable snapshots rather than eyeballs.',
];

const BUILD_COMMANDS = [
  'git clone https://github.com/hieudoanm/open.midi.visualiser.git',
  'cd open.midi.visualiser',
  'cargo test --workspace',
  'cargo run -p open-midi-visualiser -- assets/midi/twinkle-twinkle.mid',
];

export const HowItWorks = () => (
  <Reveal duration={0.5}>
    <section id="how-it-works" className="py-16">
      <div className="mx-auto grid max-w-6xl gap-10 px-5 lg:grid-cols-2 lg:items-center">
        <div>
          <div className="badge border-primary/40 bg-primary/10 text-primary mb-4">
            How it works
          </div>
          <h2 className="m-0 text-3xl font-bold tracking-tight md:text-4xl">
            Bytes in, music theory out.
          </h2>
          <ul className="text-base-content/70 mt-6 space-y-3 text-sm">
            {STEPS.map((step) => (
              <li key={step.slice(0, 32)} className="flex gap-3">
                <PiCheck className="text-primary mt-0.5 h-5 w-5 shrink-0" />
                {step}
              </li>
            ))}
          </ul>
          <a
            href={`${GITHUB}/tree/master/docs`}
            target="_blank"
            rel="noreferrer"
            className="btn btn-neutral mt-7">
            Read the design docs
            <PiArrowRight className="h-4 w-4" />
          </a>
        </div>
        <div className="mockup-code bg-base-200 text-base-content/80 border-base-300 border text-sm">
          {BUILD_COMMANDS.map((command) => (
            <pre key={command} data-prefix="$">
              <code>{command}</code>
            </pre>
          ))}
        </div>
      </div>
    </section>
  </Reveal>
);
