//! The visualiser owns the window: waterfall and keyboard edge to edge, with
//! everything else — transport, samples, file metadata, theme — inside a
//! control drawer overlay toggled by the floating button or the `c` key.

use rune::{Color, El, col, el, row, text};
use rune_kit::Kit;

use crate::state::State;
use crate::theme;

mod chrome;
mod controls;
mod geometry;
mod keyboard;
mod piano_roll;

fn trigger(s: &State, k: &Kit) -> El {
    let _ = s;
    row()
        .items_center()
        .gap(6.0)
        .px(12.0)
        .py(7.0)
        .fill(theme::with_alpha(k.c.layer_02, 0.85))
        .radius(999.0)
        .border(1.0, k.c.border_muted)
        .child(
            text("☰ controls")
                .font(k.ty.small_medium)
                .color(k.c.text_base),
        )
        .on_press(|s: &mut State| s.toggle_controls())
        .key("controls-trigger")
}

/// The dimmed backdrop plus right-hand drawer, covering the whole window.
fn overlay(s: &State, k: &Kit) -> El {
    row()
        .w_full()
        .h_full()
        .child(
            el().grow(1.0)
                .flex_basis(0.0)
                .h_full()
                .fill(theme::with_alpha(Color::BLACK, 0.42))
                .on_press(|s: &mut State| s.show_controls = false),
        )
        .child(controls::drawer(s, k))
        .absolute_frac(0.0, 0.0)
        .w_full()
        .h_full()
        .key("controls-overlay")
}

pub fn view(s: &State, k: &Kit) -> El {
    let trigger_bar = row()
        .w_full()
        .justify_end()
        .px(14.0)
        .py(12.0)
        .child(trigger(s, k))
        .absolute_frac(0.0, 0.0)
        .w_full()
        .key("trigger-bar");

    let mut root = col()
        .w_full()
        .h_full()
        .fill(k.c.page)
        .child(
            col()
                .w_full()
                .grow(1.0)
                .flex_basis(0.0)
                .child(piano_roll::piano_roll(s, k)),
        )
        .child(keyboard::keyboard(s, k))
        .child(trigger_bar)
        .on_drop_files(|s: &mut State, files, _| {
            if let Some(path) = files.first() {
                s.load_path(path.clone());
            }
        });
    if s.show_controls {
        root = root.child(overlay(s, k));
    }
    root
}
