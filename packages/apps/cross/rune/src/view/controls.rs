//! The control drawer: transport, samples, file metadata, appearance and
//! file loading — everything that is not the visualisation itself. Opened
//! with the floating button or `c`, closed with `esc` or the backdrop.

use midi_core::format_seconds;
use rune::{El, FileDialogOptions, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Slider, Switch};

use crate::state::{SAMPLES, State};
use crate::theme;

fn metric_row(k: &Kit, label: &str, value: String) -> El {
    row()
        .w_full()
        .items_center()
        .gap(8.0)
        .child(text(label).font(k.ty.caption()).color(k.c.text_faint))
        .child(el().grow(1.0))
        .child(
            text(value)
                .font(k.ty.caption())
                .color(k.c.text_base)
                .truncate(),
        )
}

fn slider_label(k: &Kit, title: &'static str, value: String) -> El {
    row()
        .w_full()
        .items_end()
        .child(text(title).font(k.ty.small_medium).color(k.c.text_base))
        .child(el().grow(1.0))
        .child(text(value).font(k.ty.caption()).color(k.c.text_muted))
}

fn sample_list(s: &State, k: &Kit) -> El {
    let mut list = col().w_full().gap(2.0);
    for (index, sample) in SAMPLES.iter().enumerate() {
        let active = s.sample_index == Some(index);
        let fill = if active {
            theme::with_alpha(theme::accent(), 0.16)
        } else {
            rune::Color::TRANSPARENT
        };
        list = list.child(
            col()
                .w_full()
                .px(8.0)
                .py(5.0)
                .radius(6.0)
                .fill(fill)
                .child(
                    text(sample.title)
                        .font(if active {
                            k.ty.small_medium
                        } else {
                            k.ty.small
                        })
                        .color(if active {
                            k.c.text_base
                        } else {
                            k.c.text_muted
                        })
                        .truncate(),
                )
                .on_press(move |s: &mut State| s.load_sample(index)),
        );
    }
    list
}

fn drawer_header(s: &State, k: &Kit) -> El {
    row()
        .w_full()
        .items_center()
        .gap(10.0)
        .child(super::chrome::brand_mark())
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
                )
                .grow(1.0)
                .flex_basis(0.0),
        )
        .child(
            Button::new("✕")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.show_controls = false)
                .build(k)
                .key("close-drawer"),
        )
}

fn playback_section(s: &State, k: &Kit) -> El {
    let play_label = if s.playing { "Pause" } else { "Play" };
    let duration = s.document.duration.max(1.0) as f32;

    let position = Slider::new("position", s.position as f32)
        .range(0.0..=duration)
        .step(0.01)
        .label("Position")
        .hide_label()
        .value_text(format!(
            "{} of {}",
            format_seconds(s.position),
            format_seconds(s.document.duration)
        ))
        .width(238.0)
        .on_change(|s: &mut State, value, _done| s.seek(f64::from(value)))
        .build(k);

    let speed = Slider::new("speed", s.speed)
        .range(0.25..=2.0)
        .step(0.05)
        .label("Speed")
        .hide_label()
        .value_text(format!("{:.2}×", s.speed))
        .width(238.0)
        .on_change(|s: &mut State, value, _done| s.speed = value)
        .build(k);

    col()
        .w_full()
        .gap(10.0)
        .child(text("Playback").font(k.ty.body_medium).color(k.c.text_base))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    Button::new(play_label)
                        .variant(ButtonVariant::Contrast)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut State| s.toggle_play())
                        .build(k)
                        .key("play"),
                )
                .child(
                    Button::new("Restart")
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut State| s.restart())
                        .build(k)
                        .key("restart"),
                ),
        )
        .child(slider_label(
            k,
            "Position",
            format!(
                "{} / {}",
                format_seconds(s.position),
                format_seconds(s.document.duration)
            ),
        ))
        .child(position)
        .child(slider_label(k, "Speed", format!("{:.2}×", s.speed)))
        .child(speed)
        .child(
            row()
                .w_full()
                .items_center()
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            text("Follow playhead")
                                .font(k.ty.small_medium)
                                .color(k.c.text_base),
                        )
                        .child(
                            text("Off shows the whole song")
                                .font(k.ty.caption())
                                .color(k.c.text_faint),
                        )
                        .grow(1.0)
                        .flex_basis(0.0),
                )
                .child(
                    Switch::new(s.follow)
                        .label("Follow playhead")
                        .hide_label()
                        .on_toggle(|s: &mut State| s.follow = !s.follow)
                        .build(k)
                        .key("follow"),
                ),
        )
        .child(el().h(4.0))
        .child(text("Samples").font(k.ty.body_medium).color(k.c.text_base))
        .child(sample_list(s, k))
}

fn file_section(s: &State, k: &Kit) -> El {
    let active = s.document.active_notes_at(s.position).len();
    col()
        .w_full()
        .gap(10.0)
        .child(text("File").font(k.ty.body_medium).color(k.c.text_base))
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
        .child(metric_row(k, "notes", s.document.notes.len().to_string()))
        .child(metric_row(k, "active", active.to_string()))
        .child(metric_row(k, "tracks", s.document.track_count.to_string()))
        .child(metric_row(
            k,
            "duration",
            format_seconds(s.document.duration),
        ))
        .child(metric_row(
            k,
            "range",
            format!(
                "{} – {}",
                midi_core::note_name(s.document.pitch_min),
                midi_core::note_name(s.document.pitch_max)
            ),
        ))
        .child(el().h(4.0))
        .child(
            text("Appearance")
                .font(k.ty.body_medium)
                .color(k.c.text_base),
        )
        .child(
            Button::new(format!("Theme: {}", s.theme.label()))
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.theme = s.theme.cycle())
                .build(k)
                .key("theme"),
        )
}

fn footer_section(s: &State, k: &Kit) -> El {
    let mut body = col().w_full().gap(6.0);
    if let Some(error) = &s.load_error {
        body = body.child(
            text(format!("load error: {error}"))
                .font(k.ty.caption())
                .color(theme::danger())
                .truncate(),
        );
    }
    body
        .child(
            text(format!(
                "{} · {} · {}",
                s.document.format, s.document.division_label, s.document.title
            ))
            .font(k.ty.caption())
            .color(k.c.text_muted)
            .truncate(),
        )
        .child(
            text("drop a .mid file anywhere · space play/pause · ← → seek ±5s · f follow · c controls · esc close — no audio is produced")
                .font(k.ty.caption())
                .color(k.c.text_faint),
        )
}

pub(super) fn drawer(s: &State, k: &Kit) -> El {
    let body = col()
        .w_full()
        .gap(10.0)
        .child(playback_section(s, k))
        .child(el().h(4.0))
        .child(file_section(s, k))
        .child(el().h(4.0))
        .child(footer_section(s, k));

    col()
        .w(320.0)
        .h_full()
        .fill(k.c.layer_01)
        .border_sides([0.0, 0.0, 0.0, 1.0], k.c.border_muted)
        .px(16.0)
        .py(14.0)
        .gap(12.0)
        .child(drawer_header(s, k))
        .child(
            col()
                .w_full()
                .min_h(0.0)
                .child(body)
                .scroll(rune::ScrollSpec::default())
                .grow(1.0)
                .flex_basis(0.0),
        )
        .key("control-drawer")
}
