//! MDRune — Native GPU-rendered Markdown viewer and lightweight editor.

mod io;
mod markdown_doc;
mod shortcuts;
mod state;
mod ui;

use std::path::PathBuf;

use rune::{App, AppSpec, Chrome, Tx, Waker};

use crate::io::IoHandle;
use crate::state::{AppState, ThemeMode, ViewMode};

fn init() -> AppState {
    let mut startup_files = Vec::new();
    let mut startup_dirs = Vec::new();
    for arg in rune::extra_args() {
        let p = PathBuf::from(arg);
        if p.is_file() {
            startup_files.push(p);
        } else if p.is_dir() {
            startup_dirs.push(p);
        }
    }

    let io = IoHandle::spawn();
    AppState::new(io, startup_files, startup_dirs)
}

fn setup(state: &mut AppState, wake: Waker) {
    state.math.set_waker(wake);
}

fn poll(state: &mut AppState, _dt: f64, _tx: &mut Tx) -> bool {
    let math_changed = state.math.changed();
    let io_changed = state.poll_io();
    math_changed || io_changed
}

fn main() {
    let chrome = Chrome {
        full_size_content: true,
        traffic_lights: Some((16.0, 25.0)),
        drag_regions: true,
    };

    let spec = AppSpec {
        setup: Some(setup),
        poll: Some(poll),
        on_key: Some(shortcuts::on_key),
        scenes: &[
            ("light", |s: &mut AppState| {
                s.scene_override = true;
                s.theme = ThemeMode::Light;
                s.zen_mode = false;
                s.current_tab_mut().mode = ViewMode::Rendered;
            }),
            ("dark", |s: &mut AppState| {
                s.scene_override = true;
                s.theme = ThemeMode::Dark;
                s.zen_mode = false;
                s.current_tab_mut().mode = ViewMode::Rendered;
            }),
            ("edit", |s: &mut AppState| {
                s.scene_override = true;
                s.theme = ThemeMode::Dark;
                s.zen_mode = false;
                s.current_tab_mut().mode = ViewMode::Edit;
            }),
            ("zen", |s: &mut AppState| {
                s.scene_override = true;
                s.theme = ThemeMode::Light;
                s.zen_mode = true;
                s.current_tab_mut().mode = ViewMode::Rendered;
            }),
        ],
        ..AppSpec::new("MDRune", (1280.0, 840.0), init, ui::view)
    };

    App::new(spec).chrome(chrome).run();
}
