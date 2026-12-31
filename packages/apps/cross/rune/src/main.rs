use open_midi_visualiser::state::State;
use open_midi_visualiser::theme;
use rune::{App, AppSpec, Cx, El, Key, KeyEvent};

fn poll(s: &mut State, t: f64, _tx: &mut rune::Tx) -> bool {
    s.tick(t)
}

fn on_key(s: &mut State, event: &KeyEvent, _: &mut rune::Tx) -> bool {
    match &event.key {
        Key::Text(text) if text == " " => s.toggle_play(),
        Key::Text(text) if text == "0" => s.restart(),
        Key::Text(text) if text == "f" => s.follow = !s.follow,
        Key::Text(text) if text == "c" => s.toggle_controls(),
        Key::Escape if s.show_controls => s.show_controls = false,
        Key::Left => s.seek(s.position - 5.0),
        Key::Right => s.seek(s.position + 5.0),
        _ => return false,
    }
    true
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let kit = theme::midi_kit(s.theme.effective(cx.system_dark()));
    open_midi_visualiser::view::view(s, &kit)
}

fn main() {
    let spec = AppSpec {
        poll: Some(poll),
        on_key: Some(on_key),
        ..AppSpec::new("Open MIDI Visualiser", (1100.0, 680.0), State::new, view)
    };
    App::new(spec)
        .on_open_files(|s, files, _| {
            if let Some(path) = files.first() {
                s.load_path(path.clone());
            }
        })
        .run();
}
