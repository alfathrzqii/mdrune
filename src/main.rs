//! MDRune — Native GPU-rendered Markdown viewer and lightweight editor.

mod io;
mod markdown_doc;
mod shortcuts;
mod state;
mod ui;

use std::path::PathBuf;

use rune::{App, AppSpec, Chrome, Tx, Waker};

use crate::io::IoHandle;
use crate::state::AppState;

fn setup(state: &mut AppState, wake: Waker) {
    state.math.set_waker(wake);
}

fn poll(state: &mut AppState, _dt: f64, _tx: &mut Tx) -> bool {
    let math_changed = state.math.changed();
    let io_changed = state.poll_io();
    math_changed || io_changed
}

fn main() {
    let startup_files: Vec<PathBuf> = std::env::args()
        .skip(1)
        .filter(|arg| !arg.starts_with('-'))
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .collect();

    let chrome = Chrome {
        full_size_content: true,
        traffic_lights: Some((16.0, 25.0)),
        drag_regions: true,
    };

    let spec = AppSpec {
        setup: Some(setup),
        poll: Some(poll),
        on_key: Some(shortcuts::on_key),
        ..AppSpec::new(
            "MDRune",
            (1280.0, 840.0),
            move || {
                let io = IoHandle::spawn();
                AppState::new(io, startup_files.clone())
            },
            ui::view,
        )
    };

    App::new(spec).chrome(chrome).run();
}
