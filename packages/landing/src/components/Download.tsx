import {
  PiAppleLogo,
  PiArrowRight,
  PiDownloadSimple,
  PiInfo,
  PiWindowsLogo,
} from 'react-icons/pi';
import { MAC_ARM64, MAC_X86_64, RELEASES, WINDOWS_X86_64 } from '@/lib/links';
import Reveal from './Reveal';

export const Download = () => (
  <Reveal duration={0.5}>
    <section id="download" className="bg-base-200 py-20">
      <div className="mx-auto max-w-6xl px-5">
        <div className="mx-auto mb-10 max-w-2xl text-center">
          <h2 className="m-0 text-3xl font-bold tracking-tight text-balance md:text-4xl">
            Download Open MIDI Visualiser
          </h2>
          <p className="text-base-content/60 mt-4 text-lg leading-8">
            Early builds are unsigned. On first launch, right-click → Open once.
          </p>
        </div>
        <div className="mx-auto grid max-w-3xl gap-5 md:grid-cols-2">
          <article className="card border-primary/30 bg-base-100 border">
            <div className="card-body p-7">
              <PiAppleLogo className="h-7 w-7" />
              <h3 className="m-0 text-xl font-semibold">macOS</h3>
              <p className="text-base-content/60 m-0 text-sm">
                macOS 14 or newer. Signed ad-hoc, drag to Applications, open any
                .mid file.
              </p>
              <a href={MAC_ARM64} className="btn btn-primary mt-4">
                <PiDownloadSimple className="h-5 w-5" />
                Apple Silicon (arm64)
              </a>
              <a href={MAC_X86_64} className="btn btn-neutral mt-2">
                <PiDownloadSimple className="h-5 w-5" />
                Intel (x86_64)
              </a>
            </div>
          </article>
          <article className="card border-base-300 bg-base-100 border">
            <div className="card-body p-7">
              <PiWindowsLogo className="h-7 w-7" />
              <h3 className="m-0 text-xl font-semibold">Windows</h3>
              <p className="text-base-content/60 m-0 text-sm">
                Portable single-file executable — no installer, no admin rights,
                no leftover state.
              </p>
              <a href={WINDOWS_X86_64} className="btn btn-neutral mt-4">
                <PiDownloadSimple className="h-5 w-5" />
                Windows (x86_64)
              </a>
              <a
                href={RELEASES}
                target="_blank"
                rel="noreferrer"
                className="btn btn-ghost mt-2">
                All releases
                <PiArrowRight className="h-4 w-4" />
              </a>
            </div>
          </article>
        </div>
        <div className="border-base-300 bg-base-100 rounded-box mx-auto mt-6 flex max-w-3xl items-start gap-3 border p-4">
          <PiInfo className="mt-0.5 h-5 w-5 shrink-0" />
          <div>
            <h3 className="font-semibold">Silent by design</h3>
            <p className="text-sm">
              The visualiser renders note timing and never synthesises audio,
              never phones home, and never touches the network. Your MIDI files
              stay exactly where you put them — the whole data flow is auditable
              in the source.
            </p>
          </div>
        </div>
      </div>
    </section>
  </Reveal>
);
