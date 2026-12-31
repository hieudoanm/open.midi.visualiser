//! The live piano keyboard, adapted from the Duolingo music game's white/black key model.

use midi_core::is_black_key;
use rune::{Color, El, Shape, canvas, col, text};
use rune_kit::Kit;

use crate::state::State;
use crate::theme;

const WHITE_W: f32 = 10.0;
const KEY_H: f32 = 34.0;

fn keyboard_range(s: &State) -> (u8, u8) {
    let lo = (s.document.pitch_min / 12) * 12;
    let hi = ((s.document.pitch_max / 12) + 1) * 12 - 1;
    (lo.max(21), hi.min(108))
}

fn white_index(key: u8, lo: u8) -> usize {
    (lo..key)
        .filter(|candidate| !is_black_key(*candidate))
        .count()
}

fn active_color(s: &State, key: u8) -> Option<Color> {
    s.document
        .active_notes_at(s.position)
        .into_iter()
        .find(|note| note.key == key)
        .map(|note| theme::channel(note.channel))
}

pub(super) fn keyboard(s: &State, k: &Kit) -> El {
    let (lo, hi) = keyboard_range(s);
    let white_count = (lo..=hi).filter(|key| !is_black_key(*key)).count().max(1);
    let vw = white_count as f32 * WHITE_W;
    let white_fill = Color {
        r: 0.94,
        g: 0.94,
        b: 0.96,
        a: 1.0,
    };
    let white_rest = Color {
        r: 0.84,
        g: 0.85,
        b: 0.89,
        a: 1.0,
    };
    let black_fill = Color {
        r: 0.035,
        g: 0.04,
        b: 0.06,
        a: 1.0,
    };

    let mut whites = Shape::new().rect([0.0, 0.0, vw, KEY_H], white_rest);
    for key in lo..=hi {
        if is_black_key(key) {
            continue;
        }
        let x = white_index(key, lo) as f32 * WHITE_W;
        let fill = active_color(s, key).unwrap_or(white_fill);
        whites = whites.rounded_rect([x + 0.18, 0.25, WHITE_W - 0.36, KEY_H - 0.5], 0.65, fill);
    }

    let black_w = WHITE_W * 0.62;
    let mut keys = whites;
    for key in lo..=hi {
        if !is_black_key(key) {
            continue;
        }
        let boundary = white_index(key, lo) as f32 * WHITE_W;
        let x = boundary - black_w * 0.5;
        let fill = active_color(s, key).unwrap_or(black_fill);
        keys = keys.rounded_rect([x, 0.25, black_w, KEY_H * 0.62], 0.5, fill);
        if active_color(s, key).is_none() {
            keys = keys.rounded_rect(
                [x + 0.45, 0.45, black_w - 0.9, 1.2],
                0.4,
                theme::with_alpha(Color::WHITE, 0.08),
            );
        }
    }

    col()
        .w_full()
        .gap(4.0)
        .child(
            canvas(keys.view_box(vw, KEY_H))
                .key("keyboard")
                .w_full()
                .aspect_ratio(vw / KEY_H)
                .fill(k.c.layer_01)
                .border(1.0, k.c.border_muted)
                .radius(9.0),
        )
        .child(
            text(format!(
                "{} – {} · active keys are channel-colored",
                midi_core::note_name(lo),
                midi_core::note_name(hi)
            ))
            .font(k.ty.caption())
            .color(k.c.text_faint),
        )
}
