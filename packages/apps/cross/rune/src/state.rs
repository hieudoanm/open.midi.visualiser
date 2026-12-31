//! Application state: the parsed document, playback clock, loading and theme.

use std::path::{Path, PathBuf};

use midi_core::MidiDocument;

pub const SAMPLE_MIDI: &[u8] = include_bytes!("../../../../../assets/midi/twinkle-twinkle.mid");
pub const SAMPLE_NAME: &str = "Twinkle Twinkle Little Star";

pub struct State {
    pub document: MidiDocument,
    pub source_label: String,
    pub load_error: Option<String>,
    pub playing: bool,
    pub position: f64,
    pub speed: f32,
    pub follow: bool,
    pub last_frame: Option<f64>,
    pub theme: ThemeMode,
}

impl State {
    pub fn new() -> Self {
        let mut state = Self::sample();
        if let Some(path) = cli_midi_path() {
            state.load_path(path);
        }
        state
    }

    /// Construct the bundled-sample state.
    ///
    /// # Panics
    ///
    /// Panics if the embedded sample is malformed; the unit tests keep this impossible.
    pub fn sample() -> Self {
        let document = MidiDocument::parse(SAMPLE_MIDI, SAMPLE_NAME)
            .unwrap_or_else(|error| panic!("bundled sample must parse: {error}"));
        Self {
            document,
            source_label: format!("bundled sample · {SAMPLE_NAME}"),
            load_error: None,
            playing: true,
            position: 0.0,
            speed: 1.0,
            follow: true,
            last_frame: None,
            theme: ThemeMode::from_env(),
        }
    }

    pub fn load_sample(&mut self) {
        *self = Self::sample();
    }

    pub fn load_path(&mut self, path: PathBuf) {
        let fallback = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .filter(|stem| !stem.is_empty())
            .unwrap_or("untitled")
            .to_string();
        match std::fs::read(&path) {
            Ok(bytes) => match MidiDocument::parse(&bytes, &fallback) {
                Ok(document) => {
                    self.document = document;
                    self.source_label = display_path(&path);
                    self.load_error = None;
                    self.position = 0.0;
                    self.playing = true;
                }
                Err(error) => {
                    self.load_error = Some(format!("{}: {error}", display_path(&path)));
                }
            },
            Err(error) => {
                self.load_error = Some(format!("{}: {error}", display_path(&path)));
            }
        }
    }

    /// Advance the visual playback clock. Rune supplies a monotonically increasing frame time;
    /// the delta is clamped so hiding the window or a long breakpoint does not jump the song.
    pub fn tick(&mut self, time: f64) -> bool {
        let mut changed = false;
        if self.playing {
            if let Some(last) = self.last_frame {
                let delta = (time - last).clamp(0.0, 0.10) * f64::from(self.speed);
                if delta > 0.0 {
                    self.position += delta;
                    changed = true;
                }
            }
            if self.position >= self.document.duration {
                self.position = self.document.duration;
                self.playing = false;
                changed = true;
            }
        }
        self.last_frame = Some(time);
        changed
    }

    pub fn toggle_play(&mut self) {
        if !self.playing && self.position >= self.document.duration {
            self.position = 0.0;
        }
        self.playing = !self.playing;
    }

    pub fn restart(&mut self) {
        self.position = 0.0;
        self.playing = true;
    }

    pub fn seek(&mut self, seconds: f64) {
        self.position = seconds.clamp(0.0, self.document.duration);
    }
}

fn display_path(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .map_or_else(|| path.display().to_string(), str::to_string)
}

fn cli_midi_path() -> Option<PathBuf> {
    std::env::args_os().skip(1).map(PathBuf::from).find(|path| {
        path.extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                matches!(
                    extension.to_ascii_lowercase().as_str(),
                    "mid" | "midi" | "rmi"
                )
            })
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    /// `RUNE_THEME=light|dark|system` overrides the OS appearance (used by e2e).
    pub fn from_env() -> Self {
        match std::env::var("RUNE_THEME").as_deref() {
            Ok("light") => Self::Light,
            Ok("dark") => Self::Dark,
            _ => Self::System,
        }
    }

    pub fn effective(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }

    #[must_use]
    pub fn cycle(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Auto",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_sample_is_the_full_twinkle_melody() {
        let document = MidiDocument::parse(SAMPLE_MIDI, SAMPLE_NAME).unwrap();
        assert_eq!(document.title, SAMPLE_NAME);
        assert_eq!(document.notes.len(), 42);
        assert!(document.duration > 19.0);
        assert!(document.duration < 20.0);
        assert_eq!(document.pitch_min, 60);
        assert_eq!(document.pitch_max, 69);
    }

    #[test]
    fn playback_clock_advances_and_stops_at_the_end() {
        let mut state = State::sample();
        assert!(!state.tick(10.0));
        assert!(state.tick(10.1));
        assert!(state.position > 0.0);
        state.seek(state.document.duration + 1.0);
        state.tick(10.2);
        assert!(!state.playing);
        assert_eq!(state.position, state.document.duration);
    }
}
