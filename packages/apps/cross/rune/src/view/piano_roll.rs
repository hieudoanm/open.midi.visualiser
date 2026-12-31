//! The scrolling note waterfall: time horizontally, pitch vertically.

use midi_core::{MidiDocument, NoteEvent, is_black_key};
use rune::{Color, El, LineCap, Shape, canvas, col};
use rune_kit::Kit;

use crate::state::State;
use crate::theme;

const VW: f32 = 100.0;
const VH: f32 = 54.0;
const FOLLOW_WINDOW_SECONDS: f64 = 8.0;
const PLAYHEAD_TRAIL_SECONDS: f64 = 2.4;

fn pitch_range(document: &MidiDocument) -> (u8, u8) {
    let lo = document.pitch_min.saturating_sub(2);
    let hi = document.pitch_max.saturating_add(2).min(127);
    if hi.saturating_sub(lo) < 11 {
        (lo.saturating_sub(3), hi.saturating_add(3).min(127))
    } else {
        (lo, hi)
    }
}

fn viewport(s: &State) -> (f64, f64) {
    if s.follow {
        let start = s.position - PLAYHEAD_TRAIL_SECONDS;
        (start, start + FOLLOW_WINDOW_SECONDS)
    } else {
        (0.0, s.document.duration.max(1.0))
    }
}

fn x_at(seconds: f64, start: f64, end: f64) -> f32 {
    ((seconds - start) / (end - start).max(0.001)) as f32 * VW
}

fn lane_geometry(key: u8, lo: u8, lanes: usize) -> (f32, f32) {
    let lane_h = VH / lanes.max(1) as f32;
    let y = VH - f32::from(key - lo + 1) * lane_h;
    (y, lane_h)
}

fn note_fill(note: &NoteEvent, active: bool) -> Color {
    let color = theme::channel(note.channel);
    if active {
        color
    } else {
        let velocity_alpha = 0.38 + 0.38 * f32::from(note.velocity) / 127.0;
        theme::with_alpha(color, velocity_alpha)
    }
}

fn grid(mut shape: Shape, lo: u8, hi: u8, start: f64, end: f64, k: &Kit) -> Shape {
    let lanes = usize::from(hi - lo) + 1;
    for key in lo..=hi {
        let (y, lane_h) = lane_geometry(key, lo, lanes);
        if is_black_key(key) {
            shape = shape.rect(
                [0.0, y, VW, lane_h],
                theme::with_alpha(k.c.text_base, 0.025),
            );
        }
        if key % 12 == 0 {
            shape = shape.line(
                [0.0, y],
                [VW, y],
                0.22,
                LineCap::Butt,
                theme::with_alpha(k.c.text_base, 0.16),
            );
        }
    }

    let first_second = start.ceil().max(0.0) as u64;
    let last_second = end.ceil().max(0.0) as u64;
    for second in first_second..=last_second {
        let x = x_at(second as f64, start, end);
        if (0.0..=VW).contains(&x) {
            let strong = second % 5 == 0;
            shape = shape.line(
                [x, 0.0],
                [x, VH],
                if strong { 0.28 } else { 0.14 },
                LineCap::Butt,
                theme::with_alpha(k.c.text_base, if strong { 0.22 } else { 0.09 }),
            );
        }
    }
    shape
}

fn notes(mut shape: Shape, s: &State, lo: u8, hi: u8, start: f64, end: f64) -> Shape {
    let lanes = usize::from(hi - lo) + 1;
    for note in &s.document.notes {
        if note.end < start || note.start > end {
            continue;
        }
        let x0 = x_at(note.start, start, end).clamp(0.0, VW);
        let x1 = x_at(note.end, start, end).clamp(0.0, VW);
        let width = (x1 - x0).max(0.45);
        if x0 >= VW || x0 + width <= 0.0 {
            continue;
        }
        let (y, lane_h) = lane_geometry(note.key, lo, lanes);
        let note_h = (lane_h * 0.72).max(0.55);
        let note_y = y + (lane_h - note_h) * 0.5;
        let active = note.is_active_at(s.position);
        let fill = note_fill(note, active);
        if active {
            shape = shape.rounded_rect(
                [x0 - 0.16, note_y - 0.12, width + 0.32, note_h + 0.24],
                0.35,
                theme::with_alpha(fill, 0.30),
            );
        }
        shape = shape.rounded_rect([x0, note_y, width, note_h], 0.28, fill);
    }
    shape
}

pub(super) fn piano_roll(s: &State, k: &Kit) -> El {
    let (lo, hi) = pitch_range(&s.document);
    let (start, end) = viewport(s);
    let mut shape = Shape::new().rounded_rect(
        [0.0, 0.0, VW, VH],
        2.0,
        theme::with_alpha(k.c.text_base, 0.025),
    );
    shape = grid(shape, lo, hi, start, end, k);
    shape = notes(shape, s, lo, hi, start, end);
    let cursor_x = x_at(s.position, start, end).clamp(0.0, VW);
    shape = shape
        .line(
            [cursor_x, 0.0],
            [cursor_x, VH],
            0.42,
            LineCap::Butt,
            theme::accent(),
        )
        .line(
            [cursor_x, 0.0],
            [cursor_x, VH],
            1.15,
            LineCap::Butt,
            theme::with_alpha(theme::accent(), 0.16),
        );

    col().w_full().child(
        canvas(shape.view_box(VW, VH))
            .key("piano-roll")
            .w_full()
            .aspect_ratio(VW / VH)
            .fill(k.c.layer_01)
            .border(1.0, k.c.border_muted)
            .radius(10.0),
    )
}
