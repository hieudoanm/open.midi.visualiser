//! Shared keyboard geometry: the waterfall lanes and the piano keys use the
//! same x-positions so bars visually land on their keys. The range is the
//! full 88-key piano — A0 (21) through C8 (108) — regardless of the loaded
//! document's span.

use midi_core::is_black_key;

pub(crate) const KEY_LO: u8 = 21;
pub(crate) const KEY_HI: u8 = 108;
pub(crate) const WHITE_W: f32 = 10.0;
pub(crate) const BLACK_W: f32 = WHITE_W * 0.62;

pub(crate) fn white_index(key: u8) -> usize {
    (KEY_LO..key)
        .filter(|candidate| !is_black_key(*candidate))
        .count()
}

pub(crate) fn white_count() -> usize {
    (KEY_LO..=KEY_HI).filter(|key| !is_black_key(*key)).count()
}

pub(crate) fn keyboard_width() -> f32 {
    white_count() as f32 * WHITE_W
}

/// X position and width of a key lane, in keyboard-width units.
pub(crate) fn key_lane(key: u8) -> (f32, f32) {
    if is_black_key(key) {
        let boundary = white_index(key) as f32 * WHITE_W;
        (boundary - BLACK_W * 0.5, BLACK_W)
    } else {
        (white_index(key) as f32 * WHITE_W, WHITE_W)
    }
}
