//! Top pane toolbar: file actions, Read/Edit/Raw switcher, copy, print, theme, Zen.

use rune::row;
use rune_kit::shell::Toolbar;
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};

use crate::io::IoCommand;
use crate::state::{AppState, ViewMode};

pub fn build_toolbar(state: &AppState, k: &Kit) -> Toolbar {
    let title = state.current_tab().display_title();
    let mode = state.current_tab().mode;

    let actions = row()
        .key("toolbar-actions")
        .gap(4.0)
        .center_y()
        .child(
            Button::new("Open")
                .control_size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut AppState| s.io.send(IoCommand::OpenFileDialog))
                .build(k)
                .key("tb-open"),
        )
        .child(
            Button::new("Paste")
                .control_size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut AppState| {
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        if let Ok(text) = cb.get_text() {
                            s.paste_markdown(&text);
                        }
                    }
                })
                .build(k)
                .key("tb-paste"),
        )
        .child(
            Button::new("URL")
                .control_size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut AppState| s.url_dialog_open = !s.url_dialog_open)
                .build(k)
                .key("tb-url"),
        )
        .child(
            Button::new("Read")
                .control_size(ControlSize::Small)
                .variant(if mode == ViewMode::Rendered {
                    ButtonVariant::Contrast
                } else {
                    ButtonVariant::Ghost
                })
                .on_press(|s: &mut AppState| {
                    let t = s.current_tab_mut();
                    t.recompute_metadata();
                    t.mode = ViewMode::Rendered;
                })
                .build(k)
                .key("tb-read"),
        )
        .child(
            Button::new("Edit")
                .control_size(ControlSize::Small)
                .variant(if mode == ViewMode::Edit {
                    ButtonVariant::Contrast
                } else {
                    ButtonVariant::Ghost
                })
                .on_press(|s: &mut AppState| s.current_tab_mut().mode = ViewMode::Edit)
                .build(k)
                .key("tb-edit"),
        )
        .child(
            Button::new("Raw")
                .control_size(ControlSize::Small)
                .variant(if mode == ViewMode::Raw {
                    ButtonVariant::Contrast
                } else {
                    ButtonVariant::Ghost
                })
                .on_press(|s: &mut AppState| s.current_tab_mut().mode = ViewMode::Raw)
                .build(k)
                .key("tb-raw"),
        )
        .child(
            Button::new("Copy")
                .control_size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut AppState| {
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        let _ = cb.set_text(s.current_tab().content().to_string());
                        s.status_message = Some("Copied Markdown".into());
                    }
                })
                .build(k)
                .key("tb-copy"),
        )
        .child(
            Button::new(if state.theme.is_dark() { "Light" } else { "Dark" })
                .control_size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut AppState| {
                    s.theme = s.theme.toggle();
                    s.persist_config();
                })
                .build(k)
                .key("tb-theme"),
        )
        .child(
            Button::new("Zen")
                .control_size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut AppState| {
                    s.zen_mode = !s.zen_mode;
                    s.persist_config();
                })
                .build(k)
                .key("tb-zen"),
        );

    Toolbar::new().title(title).trailing(actions)
}
