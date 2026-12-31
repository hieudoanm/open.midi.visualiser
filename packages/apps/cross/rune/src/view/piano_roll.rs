//! The falling-note waterfall: pitch horizontally, time vertically.
//!
//! Notes fall downward toward the playhead, which sits just above the
//! keyboard — the orientation every piano player knows from falling-note
//! visualisers. Lane x-positions share `geometry` with the keyboard below,
//! so a bar crosses the playhead exactly above the key it belongs to.

use midi_core::{NoteEvent, is_black_key};
use rune::{Color, El, LineCap, Shape, canvas, col};
use rune_kit::Kit;

use crate::state::State;
use crate::theme;

use super::geometry;

const VH: f32 = 300.0;
const FOLLOW_WINDOW_SECONDS: f64 = 8.0;
/// Fraction of the waterfall height where the playhead rests in follow mode.
const PLAYHEAD_FRACTION: f32 = 0.82;

fn lane_width() -> f32 {
    geometry::keyboard_width()
}

fn follow_scale() -> f64 {
    f64::from(VH) / FOLLOW_WINDOW_SECONDS
}

fn follow_playhead_y() -> f32 {
    VH * PLAYHEAD_FRACTION
}

/// Y position of a time in follow mode: future above, past below the playhead.
fn follow_y(seconds: f64, position: f64) -> f32 {
    (f64::from(follow_playhead_y()) - (seconds - position) * follow_scale()) as f32
}

/// Y position of a time in overview mode: the whole file compressed into view.
fn overview_y(seconds: f64, duration: f64) -> f32 {
    (seconds / duration.max(0.001)) as f32 * VH
}

fn y_at(seconds: f64, s: &State) -> f32 {
    if s.follow {
        follow_y(seconds, s.position)
    } else {
        overview_y(seconds, s.document.duration)
    }
}

fn playhead_y(s: &State) -> f32 {
    if s.follow {
        follow_playhead_y()
    } else {
        overview_y(s.position, s.document.duration)
    }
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

fn grid(mut shape: Shape, s: &State, k: &Kit) -> Shape {
    let vw = lane_width();
    // Black-key lanes: vertical stripes exactly where the black keys sit.
    for key in geometry::KEY_LO..=geometry::KEY_HI {
        if is_black_key(key) {
            let (x, width) = geometry::key_lane(key);
            shape = shape.rect([x, 0.0, width, VH], theme::with_alpha(k.c.text_base, 0.05));
        }
        if key % 12 == 0 {
            let (x, _) = geometry::key_lane(key);
            shape = shape.line(
                [x, 0.0],
                [x, VH],
                0.22,
                LineCap::Butt,
                theme::with_alpha(k.c.text_base, 0.14),
            );
        }
    }

    // Second grid: horizontal lines. In follow mode the window moves with the
    // playhead; in overview the whole duration is visible.
    let (window_start, window_end) = if s.follow {
        let scale = follow_scale();
        (
            s.position - f64::from(follow_playhead_y()) / scale,
            s.position + f64::from(VH - follow_playhead_y()) / scale,
        )
    } else {
        (0.0, s.document.duration)
    };
    let first_second = window_start.ceil().max(0.0) as u64;
    let last_second = window_end.ceil().max(0.0) as u64;
    for second in first_second..=last_second.min(first_second + 4000) {
        let y = y_at(second as f64, s);
        if (0.0..=VH).contains(&y) {
            let strong = second % 5 == 0;
            shape = shape.line(
                [0.0, y],
                [vw, y],
                if strong { 0.28 } else { 0.14 },
                LineCap::Butt,
                theme::with_alpha(k.c.text_base, if strong { 0.20 } else { 0.08 }),
            );
        }
    }
    shape
}

fn notes(mut shape: Shape, s: &State) -> Shape {
    for note in &s.document.notes {
        // The bar's bottom edge is its onset, top edge its release — as time
        // advances the whole bar sinks past the playhead.
        let onset_y = y_at(note.start, s);
        let release_y = y_at(note.end, s);
        let y0 = release_y.min(onset_y);
        let y1 = release_y.max(onset_y);
        if y1 < 0.0 || y0 > VH {
            continue;
        }
        let top = y0.max(0.0);
        let height = (y1 - y0).max(1.2).min(VH - top);
        let (lane_x, lane_w) = geometry::key_lane(note.key);
        let inset = if is_black_key(note.key) { 0.1 } else { 0.18 };
        let x = lane_x + inset;
        let width = (lane_w - inset * 2.0).max(0.6);
        let active = note.is_active_at(s.position);
        let fill = note_fill(note, active);
        if active {
            shape = shape.rounded_rect(
                [x - 0.14, top - 0.14, width + 0.28, height + 0.28],
                0.4,
                theme::with_alpha(fill, 0.30),
            );
        }
        shape = shape.rounded_rect([x, top, width, height], 0.32, fill);
    }
    shape
}

pub(super) fn piano_roll(s: &State, k: &Kit) -> El {
    let vw = lane_width();
    let mut shape = Shape::new().rounded_rect(
        [0.0, 0.0, vw, VH],
        2.0,
        theme::with_alpha(k.c.text_base, 0.025),
    );
    shape = grid(shape, s, k);
    shape = notes(shape, s);
    let cursor_y = playhead_y(s).clamp(0.0, VH);
    shape = shape
        .line(
            [0.0, cursor_y],
            [vw, cursor_y],
            0.42,
            LineCap::Butt,
            theme::accent(),
        )
        .line(
            [0.0, cursor_y],
            [vw, cursor_y],
            1.15,
            LineCap::Butt,
            theme::with_alpha(theme::accent(), 0.16),
        );

    col().w_full().child(
        canvas(shape.view_box(vw, VH))
            .key("piano-roll")
            .w_full()
            .aspect_ratio(vw / VH)
            .fill(k.c.layer_01)
            .border(1.0, k.c.border_muted)
            .radius(10.0),
    )
}
