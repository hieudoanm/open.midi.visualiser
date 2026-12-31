//! Window chrome: brand/header actions and the bottom status line.

use rune::{Color, El, FileDialogOptions, Shape, canvas, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};

use crate::state::State;
use crate::theme;

fn brand_mark() -> El {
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

pub(super) fn header(s: &State, k: &Kit) -> El {
    row()
        .w_full()
        .items_center()
        .gap(10.0)
        .child(brand_mark())
        .child(
            col()
                .gap(1.0)
                .child(
                    text("Open MIDI Visualiser")
                        .font(k.ty.body_medium)
                        .color(k.c.text_base),
                )
                .child(
                    text(&s.source_label)
                        .font(k.ty.caption())
                        .color(k.c.text_faint)
                        .truncate(),
                ),
        )
        .child(el().grow(1.0))
        .child(
            Button::new("Sample")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.load_sample(0))
                .build(k)
                .key("sample"),
        )
        .child(
            Button::new("Open MIDI…")
                .variant(ButtonVariant::Contrast)
                .control_size(ControlSize::Small)
                .on_press(|_: &mut State, tx: &mut rune::Tx| {
                    let options = FileDialogOptions::new()
                        .filter("MIDI files", &["mid", "midi", "rmi"])
                        .add_to_recent(false);
                    tx.open_file(options, |s: &mut State, result, _| match result {
                        Ok(Some(path)) => s.load_path(path),
                        Ok(None) => {}
                        Err(error) => s.load_error = Some(error.to_string()),
                    });
                })
                .build(k)
                .key("open"),
        )
        .child(
            Button::new(s.theme.label())
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.theme = s.theme.cycle())
                .build(k)
                .key("theme"),
        )
}

pub(super) fn footer(s: &State, k: &Kit) -> El {
    let mut bar = row().w_full().items_center().gap(12.0);
    if let Some(error) = &s.load_error {
        bar = bar.child(
            text(format!("load error: {error}"))
                .font(k.ty.caption())
                .color(theme::danger())
                .truncate(),
        );
    } else {
        bar = bar.child(
            text(
                "drop a .mid file anywhere · space is visual playback only — no audio is produced",
            )
            .font(k.ty.caption())
            .color(k.c.text_faint)
            .truncate(),
        );
    }
    bar.child(el().grow(1.0)).child(
        text(format!(
            "{} · {} · {}",
            s.document.format, s.document.division_label, s.document.title
        ))
        .font(k.ty.caption())
        .color(k.c.text_muted)
        .truncate(),
    )
}
