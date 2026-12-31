//! The live piano keyboard: the full 88-key range, A0 through C8.
//!
//! Keys light in their channel colour while notes are active at the playhead
//! position. The range never adapts to the document — the keyboard is the
//! fixed instrument every visualisation is read against, and it shares
//! x-geometry with the waterfall above so bars land on their keys.

use midi_core::is_black_key;
use rune::{El, Shape, canvas, col, row, text};
use rune_kit::Kit;

use crate::state::State;
use crate::theme;

use super::geometry;

const WHITE_H: f32 = 26.0;
const BLACK_H: f32 = WHITE_H * 0.62;

fn white_key(shape: Shape, k: &Kit, key: u8, lit: Option<rune::Color>) -> Shape {
    let x = geometry::white_index(key) as f32 * geometry::WHITE_W;
    let fill = lit.unwrap_or(k.c.layer_03);
    shape.rounded_rect(
        [x + 0.18, 0.25, geometry::WHITE_W - 0.36, WHITE_H - 0.5],
        0.65,
        fill,
    )
}

fn black_key(shape: Shape, k: &Kit, key: u8, lit: Option<rune::Color>) -> Shape {
    let boundary = geometry::white_index(key) as f32 * geometry::WHITE_W;
    let x = boundary - geometry::BLACK_W * 0.5;
    let base = lit.unwrap_or_else(|| theme::with_alpha(k.c.text_base, 0.92));
    shape.rounded_rect([x, 0.0, geometry::BLACK_W, BLACK_H], 0.34, base)
}

pub(super) fn keyboard(s: &State, k: &Kit) -> El {
    let vw = geometry::keyboard_width();

    let mut lit: std::collections::HashMap<u8, rune::Color> = std::collections::HashMap::new();
    for note in &s.document.notes {
        if note.is_active_at(s.position) {
            lit.insert(note.key, theme::channel(note.channel));
        }
    }

    let mut shape = Shape::new().rounded_rect(
        [0.0, 0.0, vw, WHITE_H],
        1.6,
        theme::with_alpha(k.c.text_base, 0.03),
    );
    for key in geometry::KEY_LO..=geometry::KEY_HI {
        if !is_black_key(key) {
            shape = white_key(shape, k, key, lit.get(&key).copied());
        }
    }
    for key in geometry::KEY_LO..=geometry::KEY_HI {
        if is_black_key(key) {
            shape = black_key(shape, k, key, lit.get(&key).copied());
        }
    }

    col()
        .w_full()
        .gap(4.0)
        .child(
            row().w_full().child(
                canvas(shape.view_box(vw, WHITE_H))
                    .key("keyboard")
                    .w_full()
                    .aspect_ratio(vw / WHITE_H)
                    .fill(k.c.layer_01)
                    .border(1.0, k.c.border_muted)
                    .radius(8.0),
            ),
        )
        .child(
            text("A0 – C8 · 88 keys")
                .font(k.ty.caption())
                .color(k.c.text_faint),
        )
}
