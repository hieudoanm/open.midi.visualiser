//! The live piano keyboard: the full 88-key range, A0 through C8.
//!
//! Keys light in their channel colour while notes are active at the playhead
//! position. The range never adapts to the document — the keyboard is the
//! fixed instrument every visualisation is read against, and it shares
//! x-geometry with the waterfall above so bars land on their keys. Keys use
//! realistic fixed colours — ivory whites, ebony blacks — because they picture
//! a physical instrument rather than theme chrome.

use midi_core::is_black_key;
use rune::{Color, El, Shape, canvas, col, row, text};
use rune_kit::Kit;

use crate::state::State;
use crate::theme;

use super::geometry;

const WHITE_H: f32 = 26.0;
const BLACK_H: f32 = WHITE_H * 0.62;

fn key_color(value: &str) -> Color {
    rune::color::hex(value).unwrap_or(Color::WHITE)
}

fn white_key(shape: Shape, key: u8, lit: Option<Color>) -> Shape {
    let x = geometry::white_index(key) as f32 * geometry::WHITE_W;
    let fill = lit.unwrap_or_else(|| key_color("#e9e9ee"));
    shape.rounded_rect(
        [x + 0.18, 0.25, geometry::WHITE_W - 0.36, WHITE_H - 0.5],
        0.65,
        fill,
    )
}

fn black_key(shape: Shape, key: u8, lit: Option<Color>) -> Shape {
    let boundary = geometry::white_index(key) as f32 * geometry::WHITE_W;
    let x = boundary - geometry::BLACK_W * 0.5;
    let fill = lit.unwrap_or_else(|| key_color("#17171c"));
    shape.rounded_rect([x, 0.0, geometry::BLACK_W, BLACK_H], 0.34, fill)
}

pub(super) fn keyboard(s: &State, k: &Kit) -> El {
    let vw = geometry::keyboard_width();

    let mut lit: std::collections::HashMap<u8, Color> = std::collections::HashMap::new();
    for note in &s.document.notes {
        if note.is_active_at(s.position) {
            lit.insert(note.key, theme::channel(note.channel));
        }
    }

    let mut shape = Shape::new().rect([0.0, 0.0, vw, WHITE_H], key_color("#0c0c10"));
    for key in geometry::KEY_LO..=geometry::KEY_HI {
        if !is_black_key(key) {
            shape = white_key(shape, key, lit.get(&key).copied());
        }
    }
    for key in geometry::KEY_LO..=geometry::KEY_HI {
        if is_black_key(key) {
            shape = black_key(shape, key, lit.get(&key).copied());
        }
    }

    col()
        .w_full()
        .child(
            row().w_full().child(
                canvas(shape.view_box(vw, WHITE_H))
                    .key("keyboard")
                    .w_full()
                    .aspect_ratio(vw / WHITE_H),
            ),
        )
        .child(
            text("A0 – C8 · 88 keys")
                .font(k.ty.caption())
                .color(k.c.text_faint)
                .px(6.0)
                .py(2.0),
        )
}
