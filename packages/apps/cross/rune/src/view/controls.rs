//! Playback controls and file metadata in the right-hand rail.

use midi_core::format_seconds;
use rune::{El, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Slider, Switch};

use crate::state::State;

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
    for (index, sample) in crate::state::SAMPLES.iter().enumerate() {
        let active = s.sample_index == Some(index);
        let fill = if active {
            crate::theme::with_alpha(crate::theme::accent(), 0.16)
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

pub(super) fn sidebar(s: &State, k: &Kit) -> El {
    let play_label = if s.playing { "Pause" } else { "Play" };
    let duration = s.document.duration.max(1.0) as f32;
    let active = s.document.active_notes_at(s.position).len();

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
        .w(282.0)
        .gap(10.0)
        .child(text("Playback").font(k.ty.body_medium).color(k.c.text_base))
        .child(
            row()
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
        .child(slider_label(k, "Position", format!("{} / {}", format_seconds(s.position), format_seconds(s.document.duration))))
        .child(position)
        .child(slider_label(k, "Speed", format!("{:.2}×", s.speed)))
        .child(speed)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(10.0)
                .child(
                    col()
                        .gap(1.0)
                        .child(text("Follow playhead").font(k.ty.small_medium).color(k.c.text_base))
                        .child(text("Off shows the whole song").font(k.ty.caption()).color(k.c.text_faint))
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
        .child(el().h(4.0))
        .child(text("File").font(k.ty.body_medium).color(k.c.text_base))
        .child(metric_row(k, "notes", s.document.notes.len().to_string()))
        .child(metric_row(k, "active", active.to_string()))
        .child(metric_row(k, "tracks", s.document.track_count.to_string()))
        .child(metric_row(k, "duration", format_seconds(s.document.duration)))
        .child(metric_row(
            k,
            "range",
            format!("{} – {}", midi_core::note_name(s.document.pitch_min), midi_core::note_name(s.document.pitch_max)),
        ))
        .child(el().grow(1.0))
        .child(
            text("The keyboard and waterfall highlight notes as their computed MIDI time intersects the playhead.")
                .font(k.ty.caption())
                .color(k.c.text_faint),
        )
}
