//! The brand mark, shown in the control drawer header.

use rune::{Color, El, Shape, canvas, col};
use rune_kit::Kit;

use crate::theme;

pub(super) fn brand_mark() -> El {
    let glyph = Shape::new()
        .rounded_rect([9.0, 5.0, 4.0, 17.0], 2.0, theme::channel(0))
        .rounded_rect([16.0, 2.0, 4.0, 20.0], 2.0, theme::channel(1))
        .rounded_rect([23.0, 8.0, 4.0, 14.0], 2.0, theme::channel(2))
        .rounded_rect([6.0, 19.0, 10.0, 5.0], 2.5, theme::channel(0))
        .rounded_rect([13.0, 19.0, 10.0, 5.0], 2.5, theme::channel(1))
        .rounded_rect([20.0, 19.0, 10.0, 5.0], 2.5, theme::channel(2));
    col()
        .size(30.0, 30.0)
        .center()
        .fill(Color::WHITE)
        .radius(7.0)
        .child(
            canvas(glyph.view_box(32.0, 28.0))
                .key("mark")
                .size(24.0, 22.0),
        )
}

// Kit is part of the drawer header call-site signature; referenced here so the
// module docs stay honest about the chrome having moved into the drawer.
#[allow(dead_code)]
fn _kit_marker(_: &Kit) {}
