//! Pure Standard MIDI File parsing and note-model utilities.
//!
//! The crate deliberately has no UI, filesystem, clock, or audio dependencies. It parses SMF
//! bytes into a second-based note model that can be rendered identically by any frontend.

use std::collections::{BTreeMap, HashMap};
use std::error::Error;
use std::fmt::{Display, Formatter};

use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};

/// One sounding note, in both MIDI ticks and tempo-resolved seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct NoteEvent {
    pub track: usize,
    pub channel: u8,
    pub key: u8,
    pub velocity: u8,
    pub start_tick: u64,
    pub end_tick: u64,
    pub start: f64,
    pub end: f64,
}

impl NoteEvent {
    pub fn is_active_at(&self, seconds: f64) -> bool {
        self.start <= seconds && seconds < self.end
    }
}

/// A parsed MIDI document flattened across tracks.
#[derive(Clone, Debug, PartialEq)]
pub struct MidiDocument {
    pub title: String,
    pub format: String,
    pub track_count: usize,
    pub division_label: String,
    pub duration_ticks: u64,
    pub duration: f64,
    pub notes: Vec<NoteEvent>,
    pub pitch_min: u8,
    pub pitch_max: u8,
}

impl MidiDocument {
    /// Parse Standard MIDI File bytes. `fallback_title` is used when the file carries no
    /// sequence or track name.
    pub fn parse(bytes: &[u8], fallback_title: &str) -> Result<Self, MidiParseError> {
        let smf = Smf::parse(bytes).map_err(|error| MidiParseError(error.to_string()))?;
        let timing = smf.header.timing;
        let mut raw_notes = Vec::new();
        let mut tempos = vec![(0_u64, 500_000_u32)];
        let mut max_tick = 0_u64;
        let mut title = None;

        for (track_index, track) in smf.tracks.iter().enumerate() {
            let mut tick = 0_u64;
            let mut active: HashMap<(u8, u8), (u64, u8)> = HashMap::new();
            for event in track {
                tick += u64::from(event.delta.as_int());
                max_tick = max_tick.max(tick);
                match event.kind {
                    TrackEventKind::Midi { channel, message } => {
                        let channel = channel.as_int();
                        match message {
                            MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => {
                                active.insert((channel, key.as_int()), (tick, vel.as_int()));
                            }
                            MidiMessage::NoteOn { key, .. } | MidiMessage::NoteOff { key, .. } => {
                                if let Some((start_tick, velocity)) =
                                    active.remove(&(channel, key.as_int()))
                                {
                                    let end_tick = tick.max(start_tick + 1);
                                    raw_notes.push((
                                        track_index,
                                        channel,
                                        key.as_int(),
                                        velocity,
                                        start_tick,
                                        end_tick,
                                    ));
                                }
                            }
                            _ => {}
                        }
                    }
                    TrackEventKind::Meta(MetaMessage::Tempo(microseconds)) => {
                        tempos.push((tick, microseconds.as_int()));
                    }
                    TrackEventKind::Meta(MetaMessage::TrackName(name)) if title.is_none() => {
                        let candidate = String::from_utf8_lossy(name).trim().to_string();
                        if !candidate.is_empty() {
                            title = Some(candidate);
                        }
                    }
                    _ => {}
                }
            }
            for ((channel, key), (start_tick, velocity)) in active {
                raw_notes.push((
                    track_index,
                    channel,
                    key,
                    velocity,
                    start_tick,
                    tick.max(start_tick + 1),
                ));
            }
        }

        raw_notes.sort_by_key(|note| (note.4, note.2, note.0));
        let notes = raw_notes
            .into_iter()
            .map(
                |(track, channel, key, velocity, start_tick, end_tick)| NoteEvent {
                    track,
                    channel,
                    key,
                    velocity,
                    start_tick,
                    end_tick,
                    start: tick_seconds(start_tick, timing, &tempos),
                    end: tick_seconds(end_tick, timing, &tempos),
                },
            )
            .collect::<Vec<_>>();

        let note_end = notes.iter().map(|note| note.end).fold(0.0, f64::max);
        let event_end = tick_seconds(max_tick, timing, &tempos);
        let (pitch_min, pitch_max) = notes
            .iter()
            .map(|note| note.key)
            .fold((u8::MAX, 0_u8), |(lo, hi), key| (lo.min(key), hi.max(key)));

        let has_notes = !notes.is_empty();

        Ok(Self {
            title: title.unwrap_or_else(|| fallback_title.to_string()),
            format: format!("{:?}", smf.header.format),
            track_count: smf.tracks.len(),
            division_label: division_label(timing),
            duration_ticks: max_tick,
            duration: note_end.max(event_end).max(1.0),
            notes,
            pitch_min: if has_notes { pitch_min } else { 21 },
            pitch_max: if has_notes { pitch_max } else { 108 },
        })
    }

    pub fn active_notes_at(&self, seconds: f64) -> Vec<&NoteEvent> {
        self.notes
            .iter()
            .filter(|note| note.is_active_at(seconds))
            .collect()
    }
}

/// Parse error with a small dependency-stable surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MidiParseError(pub String);

impl Display for MidiParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for MidiParseError {}

fn division_label(timing: Timing) -> String {
    match timing {
        Timing::Metrical(ppqn) => format!("{} PPQN", ppqn.as_int()),
        Timing::Timecode(fps, subframe) => {
            format!("{:.2} fps · {subframe} subframes", fps.as_f32())
        }
    }
}

fn tick_seconds(tick: u64, timing: Timing, tempos: &[(u64, u32)]) -> f64 {
    match timing {
        Timing::Metrical(ppqn) => metrical_seconds(tick, u64::from(ppqn.as_int()), tempos),
        Timing::Timecode(fps, subframe) => {
            tick as f64 / (f64::from(fps.as_f32()) * f64::from(subframe))
        }
    }
}

fn metrical_seconds(tick: u64, ppqn: u64, tempos: &[(u64, u32)]) -> f64 {
    if ppqn == 0 {
        return 0.0;
    }
    // Later tempo events at the same tick replace earlier ones. The MIDI default of
    // 500,000 µs/quarter applies only when tick zero carries no explicit tempo.
    let mut by_tick = BTreeMap::new();
    for &(change_tick, tempo) in tempos {
        by_tick.insert(change_tick, tempo);
    }
    by_tick.entry(0).or_insert(500_000);
    let changes = by_tick.into_iter().collect::<Vec<_>>();

    let mut seconds = 0.0;
    let mut last_tick = 0_u64;
    let mut last_tempo = changes[0].1;
    for &(change_tick, tempo) in changes.iter().skip(1) {
        if change_tick >= tick {
            break;
        }
        seconds +=
            (change_tick - last_tick) as f64 * f64::from(last_tempo) / 1_000_000.0 / ppqn as f64;
        last_tick = change_tick;
        last_tempo = tempo;
    }
    seconds + (tick - last_tick) as f64 * f64::from(last_tempo) / 1_000_000.0 / ppqn as f64
}

/// GM/keyboard note name using middle C = C4.
pub fn note_name(key: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let octave = i32::from(key) / 12 - 1;
    format!("{}{octave}", NAMES[usize::from(key % 12)])
}

pub fn is_black_key(key: u8) -> bool {
    matches!(key % 12, 1 | 3 | 6 | 8 | 10)
}

pub fn format_seconds(seconds: f64) -> String {
    let seconds = seconds.max(0.0);
    let minutes = (seconds / 60.0).floor() as u64;
    let rest = seconds - minutes as f64 * 60.0;
    format!("{minutes}:{rest:04.1}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn smf(events: &[u8]) -> Vec<u8> {
        let mut bytes = b"MThd\x00\x00\x00\x06\x00\x00\x00\x01\x01\xe0".to_vec();
        bytes.extend(b"MTrk");
        bytes.extend((events.len() as u32).to_be_bytes());
        bytes.extend(events);
        bytes
    }

    #[test]
    fn parses_note_times_and_names() {
        let bytes = smf(&[
            0x00, 0xff, 0x03, 0x04, b'T', b'e', b's', b't', 0x00, 0x90, 60, 100, 0x83, 0x60, 0x80,
            60, 0, 0x00, 0xff, 0x2f, 0x00,
        ]);
        let doc = MidiDocument::parse(&bytes, "fallback").unwrap();
        assert_eq!(doc.title, "Test");
        assert_eq!(doc.notes.len(), 1);
        assert_eq!(doc.notes[0].key, 60);
        assert_eq!(doc.notes[0].start, 0.0);
        assert!((doc.notes[0].end - 0.5).abs() < 1e-9);
        assert!(doc.notes[0].is_active_at(0.49));
        assert_eq!(note_name(60), "C4");
        assert_eq!(format_seconds(61.25), "1:01.2");
    }

    #[test]
    fn honors_tempo_changes() {
        let bytes = smf(&[
            0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20, // 500k us/qn
            0x00, 0x90, 60, 100, 0x81, 0x70, 0xff, 0x51, 0x03, 0x0f, 0x42,
            0x40, // after 240 ticks: 1m us/qn
            0x81, 0x70, 0x80, 60, 0, 0x00, 0xff, 0x2f, 0x00,
        ]);
        let doc = MidiDocument::parse(&bytes, "tempo").unwrap();
        assert!((doc.notes[0].end - 0.75).abs() < 1e-9);
    }

    #[test]
    fn malformed_files_error() {
        assert!(MidiDocument::parse(b"not midi", "bad").is_err());
    }
}
