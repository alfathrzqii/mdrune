//! In-document Find bar (`Cmd/Ctrl+F`).

use rune::{row, text, El};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, TextInput};

use crate::state::AppState;

pub fn build_find_bar(state: &AppState, k: &Kit) -> El {
    let counter = if state.find.edit.text.is_empty() {
        String::new()
    } else if state.find.matches.is_empty() {
        "0 / 0".to_string()
    } else {
        format!("{} / {}", state.find.active_match + 1, state.find.matches.len())
    };

    row()
        .key("find-bar")
        .w_full()
        .gap(8.0)
        .px(14.0)
        .py(8.0)
        .center_y()
        .child(
            TextInput::new(&state.find.edit)
                .placeholder("Find in document…")
                .on_edit(|s: &mut AppState| &mut s.find.edit)
                .build(k)
                .grow(1.0),
        )
        .child(
            Button::new("Search")
                .control_size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut AppState| {
                    let content = s.current_tab().content().to_string();
                    s.find.recompute(&content);
                })
                .build(k)
                .key("find-run"),
        )
        .child(text(counter).font(k.ty.small).color(k.c.text_muted))
        .child(
            Button::new("Prev")
                .control_size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut AppState| s.find.prev_match())
                .build(k)
                .key("find-prev"),
        )
        .child(
            Button::new("Next")
                .control_size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut AppState| s.find.next_match())
                .build(k)
                .key("find-next"),
        )
        .child(
            Button::new("×")
                .control_size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut AppState| s.find.open = false)
                .build(k)
                .key("find-close"),
        )
}
