//! The single visualiser screen: scrolling piano roll, live keyboard and playback controls.

use rune::{El, col, row};
use rune_kit::Kit;

use crate::state::State;

mod chrome;
mod controls;
mod geometry;
mod keyboard;
mod piano_roll;

pub fn view(s: &State, k: &Kit) -> El {
    let visual_column = col()
        .gap(10.0)
        .child(piano_roll::piano_roll(s, k))
        .child(keyboard::keyboard(s, k))
        .grow(1.0)
        .flex_basis(0.0);

    col()
        .w_full()
        .h_full()
        .fill(k.c.page)
        .px(20.0)
        .py(16.0)
        .gap(12.0)
        .child(rune::el().h(10.0))
        .child(chrome::header(s, k))
        .child(
            row()
                .w_full()
                .gap(16.0)
                .child(visual_column)
                .child(controls::sidebar(s, k))
                .grow(1.0)
                .flex_basis(0.0),
        )
        .child(chrome::footer(s, k))
        .on_drop_files(|s: &mut State, files, _| {
            if let Some(path) = files.first() {
                s.load_path(path.clone());
            }
        })
}
