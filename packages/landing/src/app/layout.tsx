import type { Metadata } from 'next';
import './globals.css';

const DESCRIPTION =
  'A native Rust desktop app that visualises Standard MIDI Files as a scrolling piano roll with a live piano keyboard. Free, open source, no accounts, no telemetry.';

const JSON_LD = {
  '@context': 'https://schema.org',
  '@graph': [
    {
      '@type': 'WebSite',
      name: 'open.midi.visualiser',
      url: 'https://hieudoanm.github.io/open.midi.visualiser/',
      description: DESCRIPTION,
    },
    {
      '@type': 'SoftwareApplication',
      name: 'Open MIDI Visualiser',
      applicationCategory: 'MultimediaApplication',
      operatingSystem: 'macOS, Windows',
      description: DESCRIPTION,
      url: 'https://hieudoanm.github.io/open.midi.visualiser/',
      offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
    },
  ],
};

export const metadata: Metadata = {
  metadataBase: new URL('https://hieudoanm.github.io/open.midi.visualiser/'),
  title: 'Open MIDI Visualiser — MIDI files as a living piano roll',
  description: DESCRIPTION,
  keywords: [
    'midi',
    'piano-roll',
    'visualiser',
    'rust',
    'macos',
    'desktop-app',
    'music',
    'local-first',
    'hieudoanm',
  ],
  openGraph: {
    title: 'Open MIDI Visualiser — MIDI files as a living piano roll',
    description: DESCRIPTION,
    url: 'https://hieudoanm.github.io/open.midi.visualiser/',
    images: ['/og.png'],
  },
  twitter: { card: 'summary_large_image', images: ['/og.png'] },
};

// Applies the stored/system theme before first paint so there is no flash.
const themeScript = `(() => {
  try {
    const stored = localStorage.getItem('theme');
    const dark = window.matchMedia('(prefers-color-scheme: dark)').matches;
    document.documentElement.dataset.theme = stored || (dark ? 'open-midi-visualiser-dark' : 'open-midi-visualiser-light');
  } catch {
    document.documentElement.dataset.theme = 'open-midi-visualiser-light';
  }
})();`;

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en" data-theme="open-midi-visualiser-light">
      <head>
        <script dangerouslySetInnerHTML={{ __html: themeScript }} />
      </head>
      <body className="bg-base-100 text-base-content min-h-screen antialiased">
        {children}
        <script
          type="application/ld+json"
          dangerouslySetInnerHTML={{ __html: JSON.stringify(JSON_LD) }}
        />
      </body>
    </html>
  );
}
