use open_midi_visualiser::state::State;
use open_midi_visualiser::theme;
use rune::{App, AppSpec, Cx, El};

fn poll(s: &mut State, t: f64, _tx: &mut rune::Tx) -> bool {
    s.tick(t)
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let kit = theme::midi_kit(s.theme.effective(cx.system_dark()));
    open_midi_visualiser::view::view(s, &kit)
}

fn main() {
    let spec = AppSpec {
        poll: Some(poll),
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
