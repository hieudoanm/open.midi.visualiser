const CHANNEL_COLORS = [
  'bg-primary',
  'bg-secondary',
  'bg-primary/70',
  'bg-secondary/70',
];

// A static snapshot of the app's waterfall: notes as horizontal bars whose
// position is pitch and whose length is duration, over a piano key spine.
const ROWS: Array<{ top: string; bars: Array<[string, string, number]> }> = [
  {
    top: '8%',
    bars: [
      ['22%', '9%', 0],
      ['48%', '6%', 1],
    ],
  },
  {
    top: '20%',
    bars: [
      ['12%', '14%', 0],
      ['60%', '10%', 2],
    ],
  },
  {
    top: '32%',
    bars: [
      ['30%', '8%', 1],
      ['44%', '16%', 0],
    ],
  },
  {
    top: '44%',
    bars: [
      ['8%', '10%', 2],
      ['36%', '12%', 0],
      ['66%', '7%', 1],
    ],
  },
  {
    top: '56%',
    bars: [
      ['18%', '18%', 0],
      ['52%', '9%', 3],
    ],
  },
  {
    top: '68%',
    bars: [
      ['40%', '11%', 1],
      ['62%', '14%', 0],
    ],
  },
  {
    top: '80%',
    bars: [
      ['10%', '8%', 3],
      ['34%', '13%', 0],
    ],
  },
];

export const PianoRollVisual = () => (
  <div className="rounded-box border-base-300 bg-base-200 relative mx-auto aspect-[4/3] w-full max-w-md border p-3">
    <div className="rounded-box border-base-300 bg-base-100 relative flex h-full w-full overflow-hidden border">
      <div className="border-base-300 flex h-full w-[12%] flex-col border-r">
        {Array.from({ length: 12 }, (_, index) => (
          <div
            key={index}
            className={`flex-1 ${index % 2 === 0 ? 'bg-base-100' : 'bg-base-300'} ${
              index === 5 ? 'bg-primary/60' : ''
            }`}
          />
        ))}
      </div>
      <div className="relative h-full flex-1">
        {ROWS.map((row) =>
          row.bars.map(([left, width, channel], barIndex) => (
            <div
              key={`${row.top}-${barIndex}`}
              className={`rounded-field absolute h-[7%] ${CHANNEL_COLORS[channel % CHANNEL_COLORS.length]}`}
              style={{ top: row.top, left, width }}
            />
          ))
        )}
        <div className="bg-primary/40 absolute inset-y-0 left-[36%] w-px" />
        <span className="text-base-content/40 absolute right-2 bottom-1 text-[10px]">
          follow playhead
        </span>
      </div>
    </div>
  </div>
);
