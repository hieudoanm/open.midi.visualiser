//! Generates the bundled sample MIDI files into `assets/midi/`.
//!
//! Every melody is a public-domain composition encoded by hand as beat
//! positions — no source MIDI files are involved, so the output is as
//! clean-licence as the tunes themselves. Format-1 files with a dedicated
//! tempo track, and multi-channel pieces split one track per channel so the
//! visualiser's channel colouring has something to chew on.
//!
//! Run from the repo root: `cargo run -p midi-core --bin gen-samples`
//! Each generated file is round-tripped through `MidiDocument::parse` — a
//! generator bug fails the run rather than shipping a corrupt sample.

use midly::num::{u4, u7, u15, u28};
use midly::{Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};

const TPQ: u16 = 480;

struct Note {
    key: u8,
    start: f64,
    dur: f64,
    vel: u8,
}

fn n(key: u8, start: f64, dur: f64) -> Note {
    Note {
        key,
        start,
        dur,
        vel: 100,
    }
}

fn nv(key: u8, start: f64, dur: f64, vel: u8) -> Note {
    Note {
        key,
        start,
        dur,
        vel,
    }
}

fn tick(beats: f64) -> u32 {
    (beats * f64::from(TPQ)).round() as u32
}

/// Build one track's events from absolute-timed notes, sorted with note-offs
/// before note-ons at the same tick so re-articulated pitches stay clean.
fn note_events(notes: &[Note], channel: u8) -> Vec<(u32, bool, u8, u8)> {
    let mut events = Vec::with_capacity(notes.len() * 2);
    for note in notes {
        events.push((tick(note.start), true, note.key, note.vel));
        events.push((tick(note.start + note.dur), false, note.key, 0));
    }
    events.sort_by_key(|(t, on, key, _)| (*t, *on, *key));
    let _ = channel;
    events
}

fn notes_track(name: &str, notes: &[Note], channel: u8, program: u8) -> Vec<TrackEvent<'static>> {
    let mut out = vec![
        TrackEvent {
            delta: u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::TrackName(name.as_bytes().to_vec().leak())),
        },
        TrackEvent {
            delta: u28::new(0),
            kind: TrackEventKind::Midi {
                channel: u4::new(channel),
                message: MidiMessage::ProgramChange {
                    program: u7::new(program),
                },
            },
        },
    ];
    let mut last = 0u32;
    for (at, on, key, vel) in note_events(notes, channel) {
        out.push(TrackEvent {
            delta: u28::new(at - last),
            kind: TrackEventKind::Midi {
                channel: u4::new(channel),
                message: if on {
                    MidiMessage::NoteOn {
                        key: u7::new(key),
                        vel: u7::new(vel),
                    }
                } else {
                    MidiMessage::NoteOff {
                        key: u7::new(key),
                        vel: u7::new(vel),
                    }
                },
            },
        });
        last = at;
    }
    out.push(TrackEvent {
        delta: u28::new(0),
        kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
    });
    out
}

fn tempo_track(title: &str, bpm: f64, beats: u8) -> Vec<TrackEvent<'static>> {
    let micros = (60_000_000.0 / bpm).round() as u32;
    vec![
        TrackEvent {
            delta: u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::TrackName(title.as_bytes().to_vec().leak())),
        },
        TrackEvent {
            delta: u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::Tempo(midly::num::u24::new(micros))),
        },
        TrackEvent {
            delta: u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::TimeSignature(beats, 2, 24, 8)),
        },
        TrackEvent {
            delta: u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
        },
    ]
}

fn write(title: &str, filename: &str, bpm: f64, beats: u8, channels: &[(&str, u8, u8, Vec<Note>)]) {
    let mut smf = Smf {
        header: Header::new(Format::Parallel, Timing::Metrical(u15::new(TPQ))),
        tracks: Vec::new(),
    };
    smf.tracks.push(tempo_track(title, bpm, beats));
    for (name, channel, program, notes) in channels {
        smf.tracks
            .push(notes_track(name, notes, *channel, *program));
    }
    let path = format!("assets/midi/{filename}");
    smf.save(&path)
        .unwrap_or_else(|e| panic!("write {path}: {e}"));
    // Round-trip: the visualiser's own parser must accept everything we emit.
    let bytes = std::fs::read(&path).expect("read back");
    let doc = midi_core::MidiDocument::parse(&bytes, filename)
        .unwrap_or_else(|e| panic!("generated {filename} must parse: {e}"));
    assert!(!doc.notes.is_empty(), "{filename} produced no notes");
    println!(
        "{filename}: {} notes, {:.1}s",
        doc.notes.len(),
        doc.duration
    );
}

/// Expand a melody written as `[(key, start, dur)]` shorthand into Notes.
fn m(events: &[(u8, f64, f64)]) -> Vec<Note> {
    events.iter().map(|&(k, s, d)| n(k, s, d)).collect()
}

// Each piece below is linear data entry: melody tables plus one write call.
#[allow(clippy::too_many_lines)]
fn main() {
    // Ode to Joy — Beethoven, Symphony No. 9 (1824), public domain.
    // Single melodic voice in C major; the canonical beginner tune.
    let ode: &[(u8, f64, f64)] = &[
        (64, 0.0, 1.0),
        (64, 1.0, 1.0),
        (65, 2.0, 1.0),
        (67, 3.0, 1.0),
        (67, 4.0, 1.0),
        (65, 5.0, 1.0),
        (64, 6.0, 1.0),
        (62, 7.0, 1.0),
        (60, 8.0, 1.0),
        (60, 9.0, 1.0),
        (62, 10.0, 1.0),
        (64, 11.0, 1.0),
        (64, 12.0, 1.5),
        (62, 13.5, 0.5),
        (62, 14.0, 2.0),
        (64, 16.0, 1.0),
        (64, 17.0, 1.0),
        (65, 18.0, 1.0),
        (67, 19.0, 1.0),
        (67, 20.0, 1.0),
        (65, 21.0, 1.0),
        (64, 22.0, 1.0),
        (62, 23.0, 1.0),
        (60, 24.0, 1.0),
        (60, 25.0, 1.0),
        (62, 26.0, 1.0),
        (64, 27.0, 1.0),
        (62, 28.0, 1.5),
        (60, 29.5, 0.5),
        (60, 30.0, 2.0),
    ];
    write(
        "Ode to Joy",
        "ode-to-joy.mid",
        108.0,
        4,
        &[("Melody", 0, 0, m(ode))],
    );

    // Happy Birthday — melody public domain in the US since the 2016 ruling.
    let hb: &[(u8, f64, f64)] = &[
        (67, 0.0, 0.75),
        (67, 0.75, 0.25),
        (69, 1.0, 1.0),
        (67, 2.0, 1.0),
        (72, 3.0, 1.0),
        (71, 4.0, 2.0),
        (67, 6.0, 0.75),
        (67, 6.75, 0.25),
        (69, 7.0, 1.0),
        (67, 8.0, 1.0),
        (74, 9.0, 1.0),
        (72, 10.0, 2.0),
        (67, 12.0, 0.75),
        (67, 12.75, 0.25),
        (79, 13.0, 1.0),
        (76, 14.0, 1.0),
        (72, 15.0, 1.0),
        (71, 16.0, 1.0),
        (69, 17.0, 2.0),
        (77, 19.0, 0.75),
        (77, 19.75, 0.25),
        (76, 20.0, 1.0),
        (72, 21.0, 1.0),
        (74, 22.0, 1.0),
        (72, 23.0, 3.0),
    ];
    write(
        "Happy Birthday",
        "happy-birthday.mid",
        120.0,
        3,
        &[("Melody", 0, 0, m(hb))],
    );

    // Mary Had a Little Lamb — traditional, public domain.
    let mary: &[(u8, f64, f64)] = &[
        (64, 0.0, 1.0),
        (62, 1.0, 1.0),
        (60, 2.0, 1.0),
        (62, 3.0, 1.0),
        (64, 4.0, 1.0),
        (64, 5.0, 1.0),
        (64, 6.0, 2.0),
        (62, 8.0, 1.0),
        (62, 9.0, 1.0),
        (62, 10.0, 2.0),
        (64, 12.0, 1.0),
        (67, 13.0, 1.0),
        (67, 14.0, 2.0),
        (64, 16.0, 1.0),
        (62, 17.0, 1.0),
        (60, 18.0, 1.0),
        (62, 19.0, 1.0),
        (64, 20.0, 1.0),
        (64, 21.0, 1.0),
        (64, 22.0, 1.0),
        (64, 23.0, 1.0),
        (62, 24.0, 1.0),
        (62, 25.0, 1.0),
        (64, 26.0, 1.0),
        (62, 27.0, 1.0),
        (60, 28.0, 4.0),
    ];
    write(
        "Mary Had a Little Lamb",
        "mary-had-a-little-lamb.mid",
        116.0,
        4,
        &[("Melody", 0, 73, m(mary))],
    );

    // Für Elise — Beethoven (1810), public domain. The famous opening in A
    // minor: right-hand figure over left-hand arpeggios, two channels.
    let rh: &[(u8, f64, f64)] = &[
        (76, 0.0, 0.5),
        (75, 0.5, 0.5),
        (76, 1.0, 0.5),
        (75, 1.5, 0.5),
        (76, 2.0, 0.5),
        (71, 2.5, 0.5),
        (74, 3.0, 0.5),
        (72, 3.5, 0.5),
        (69, 4.0, 1.0),
        (60, 5.0, 0.5),
        (64, 5.5, 0.5),
        (69, 6.0, 0.5),
        (71, 6.5, 1.0),
        (64, 7.5, 0.5),
        (68, 8.0, 0.5),
        (71, 8.5, 0.5),
        (72, 9.0, 1.0),
        (64, 10.0, 0.5),
        (76, 10.5, 0.5),
        (75, 11.0, 0.5),
        (76, 11.5, 0.5),
        (75, 12.0, 0.5),
        (76, 12.5, 0.5),
        (71, 13.0, 0.5),
        (74, 13.5, 0.5),
        (72, 14.0, 0.5),
        (69, 14.5, 1.0),
        (60, 15.5, 0.5),
        (64, 16.0, 0.5),
        (69, 16.5, 0.5),
        (71, 17.0, 1.0),
        (64, 18.0, 0.5),
        (72, 18.5, 0.5),
        (71, 19.0, 0.5),
        (69, 19.5, 1.5),
    ];
    let lh: &[(u8, f64, f64)] = &[
        (45, 4.0, 0.5),
        (52, 4.5, 0.5),
        (57, 5.0, 0.5),
        (45, 6.0, 0.5),
        (52, 6.5, 0.5),
        (57, 7.0, 0.5),
        (40, 7.5, 0.5),
        (52, 8.0, 0.5),
        (56, 8.5, 0.5),
        (45, 9.0, 0.5),
        (52, 9.5, 0.5),
        (57, 10.0, 0.5),
        (45, 14.5, 0.5),
        (52, 15.0, 0.5),
        (57, 15.5, 0.5),
        (45, 16.0, 0.5),
        (52, 16.5, 0.5),
        (57, 17.0, 0.5),
        (40, 18.0, 0.5),
        (52, 18.5, 0.5),
        (56, 19.0, 0.5),
        (45, 19.5, 0.5),
        (52, 20.0, 0.5),
        (57, 20.5, 0.5),
    ];
    write(
        "Für Elise",
        "fur-elise.mid",
        120.0,
        3,
        &[("Right Hand", 0, 40, m(rh)), ("Left Hand", 1, 40, m(lh))],
    );

    // Minuet in G major — Christian Petzold, attrib. Bach (BWV Anh. 114),
    // public domain. Two voices.
    let rh_g: &[(u8, f64, f64)] = &[
        (74, 0.0, 1.0),
        (67, 1.0, 0.5),
        (69, 1.5, 0.5),
        (71, 2.0, 0.5),
        (72, 2.5, 0.5),
        (74, 3.0, 1.0),
        (67, 4.0, 1.0),
        (67, 5.0, 1.0),
        (76, 6.0, 1.0),
        (72, 7.0, 0.5),
        (74, 7.5, 0.5),
        (76, 8.0, 0.5),
        (78, 8.5, 0.5),
        (79, 9.0, 1.0),
        (67, 10.0, 1.0),
        (67, 11.0, 1.0),
        (72, 12.0, 1.0),
        (74, 13.0, 0.5),
        (72, 13.5, 0.5),
        (71, 14.0, 0.5),
        (69, 14.5, 0.5),
        (71, 15.0, 1.0),
        (72, 16.0, 0.5),
        (71, 16.5, 0.5),
        (69, 17.0, 0.5),
        (67, 17.5, 0.5),
        (66, 18.0, 1.0),
        (67, 19.0, 0.5),
        (69, 19.5, 0.5),
        (71, 20.0, 0.5),
        (67, 20.5, 0.5),
        (71, 21.0, 1.0),
        (69, 22.0, 2.0),
    ];
    let lh_g: &[(u8, f64, f64)] = &[
        (59, 0.0, 1.0),
        (55, 1.0, 1.0),
        (57, 2.0, 1.0),
        (59, 3.0, 1.0),
        (55, 4.0, 2.0),
        (64, 6.0, 1.0),
        (60, 7.0, 2.0),
        (55, 9.0, 1.0),
        (55, 10.0, 2.0),
        (60, 12.0, 1.0),
        (62, 13.0, 1.0),
        (55, 14.0, 1.0),
        (50, 15.0, 1.0),
        (55, 16.0, 1.0),
        (52, 17.0, 1.0),
        (54, 18.0, 2.0),
        (57, 20.0, 1.0),
        (43, 21.0, 1.0),
        (55, 22.0, 2.0),
    ];
    write(
        "Minuet in G major",
        "minuet-in-g.mid",
        120.0,
        3,
        &[
            ("Right Hand", 0, 7, m(rh_g)),
            ("Left Hand", 1, 7, rh_g_lesser(m(lh_g))),
        ],
    );

    // C Major Étude — original technical study written for this visualiser:
    // scales, arpeggios and block chords across three channels, exercising
    // the channel palette and a wide keyboard span.
    let mut scale = Vec::new();
    let c_major: [u8; 8] = [60, 62, 64, 65, 67, 69, 71, 72];
    for octave in 0..3u8 {
        let shift = 12 * octave;
        for (i, key) in c_major.iter().enumerate() {
            scale.push(nv(
                key + shift,
                f64::from(octave) * 8.0 + i as f64 * 0.5,
                0.5,
                88 + octave * 10,
            ));
        }
        for (i, key) in c_major.iter().rev().enumerate().skip(1) {
            scale.push(nv(
                key + shift,
                f64::from(octave) * 8.0 + 4.0 + i as f64 * 0.5,
                0.5,
                88 + octave * 10,
            ));
        }
    }
    let mut arpeggio = Vec::new();
    for octave in 0..3u8 {
        let base = 48 + 12 * octave;
        for chord in 0..4u8 {
            let root = base + [0u8, 5, 7, 12][chord as usize];
            for (i, interval) in [0u8, 4, 7, 12].iter().enumerate() {
                arpeggio.push(nv(
                    root + interval,
                    24.0 + f64::from(octave) * 8.0 + f64::from(chord) * 2.0 + i as f64 * 0.5,
                    0.5,
                    76,
                ));
            }
        }
    }
    let mut chords = Vec::new();
    for (i, root) in [60u8, 65, 67, 60].iter().enumerate() {
        for interval in [0u8, 4, 7] {
            chords.push(nv(root + interval, 48.0 + i as f64 * 4.0, 3.5, 92));
        }
    }
    write(
        "C Major Étude",
        "c-major-etude.mid",
        132.0,
        4,
        &[
            ("Scales", 0, 0, scale),
            ("Arpeggios", 1, 24, arpeggio),
            ("Chords", 2, 48, chords),
        ],
    );
}

/// The minuet bass is quieter than the melody — velocity shading helper.
fn rh_g_lesser(notes: Vec<Note>) -> Vec<Note> {
    notes
        .into_iter()
        .map(|mut note| {
            note.vel = 72;
            note
        })
        .collect()
}
