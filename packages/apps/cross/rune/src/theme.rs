//! A focused indigo/violet theme, built through rune-kit's palette seed.

use rune::{Color, color::hex};
use rune_kit::{Kit, PaletteFocus, PaletteSeed};

pub const ACCENT: &str = "#7c5cff";
pub const DARK_BG: &str = "#090a10";
pub const DARK_FG: &str = "#f7f8fb";
pub const LIGHT_BG: &str = "#f8f8fc";
pub const LIGHT_FG: &str = "#171820";

fn color(value: &str, fallback: Color) -> Color {
    hex(value).unwrap_or(fallback)
}

pub fn midi_kit(dark: bool) -> Kit {
    let (bg, fg) = if dark {
        (DARK_BG, DARK_FG)
    } else {
        (LIGHT_BG, LIGHT_FG)
    };
    Kit::from_palette_focus(
        PaletteSeed {
            bg: color(bg, Color::BLACK),
            fg: color(fg, Color::WHITE),
            accent: color(ACCENT, Color::WHITE),
        },
        PaletteFocus::Accent,
    )
}

pub fn accent() -> Color {
    color(ACCENT, Color::WHITE)
}

pub fn success() -> Color {
    color("#36c98e", Color::WHITE)
}

pub fn warning() -> Color {
    color("#f2c94c", Color::WHITE)
}

pub fn danger() -> Color {
    color("#eb5757", Color::WHITE)
}

pub fn channel(index: u8) -> Color {
    const COLORS: [&str; 8] = [
        "#7c5cff", "#3b82f6", "#22c55e", "#f59e0b", "#ef4444", "#ec4899", "#14b8a6", "#a3e635",
    ];
    color(COLORS[usize::from(index) % COLORS.len()], Color::WHITE)
}

pub fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}
