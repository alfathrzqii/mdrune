//! Lightweight Edit and Raw source views built on `rune_kit::TextArea`.

use rune::{col, row, El};
use rune_kit::{Button, ButtonVariant, ControlSize, Divider, Kit, ScrollBarStyle, TextArea};

use crate::markdown_doc::FormatKind;
use crate::state::AppState;

pub fn build_editor(state: &AppState, k: &Kit, read_only: bool) -> El {
    let tab = state.current_tab();

    let mut root = col()
        .key(format!("editor-root-{}", tab.id))
        .w_full()
        .h_full()
        .min_h(0.0);

    if !read_only {
        let format_bar = row()
            .key("editor-format-bar")
            .gap(4.0)
            .px(16.0)
            .py(6.0)
            .child(
                Button::new("B")
                    .control_size(ControlSize::Small)
                    .variant(ButtonVariant::Ghost)
                    .on_press(|s: &mut AppState| {
                        s.current_tab_mut().format_selection(FormatKind::Bold)
                    })
                    .build(k)
                    .key("fmt-b"),
            )
            .child(
                Button::new("I")
                    .control_size(ControlSize::Small)
                    .variant(ButtonVariant::Ghost)
                    .on_press(|s: &mut AppState| {
                        s.current_tab_mut().format_selection(FormatKind::Italic)
                    })
                    .build(k)
                    .key("fmt-i"),
            )
            .child(
                Button::new("S")
                    .control_size(ControlSize::Small)
                    .variant(ButtonVariant::Ghost)
                    .on_press(|s: &mut AppState| {
                        s.current_tab_mut()
                            .format_selection(FormatKind::Strikethrough)
                    })
                    .build(k)
                    .key("fmt-s"),
            )
            .child(
                Button::new("Link")
                    .control_size(ControlSize::Small)
                    .variant(ButtonVariant::Ghost)
                    .on_press(|s: &mut AppState| {
                        s.current_tab_mut().format_selection(FormatKind::Link)
                    })
                    .build(k)
                    .key("fmt-link"),
            )
            .child(
                Button::new("Save")
                    .control_size(ControlSize::Small)
                    .variant(ButtonVariant::Contrast)
                    .on_press(|s: &mut AppState| s.save_active_tab())
                    .build(k)
                    .key("fmt-save"),
            );
        root = root
            .child(format_bar)
            .child(Divider::horizontal().build(k));
    }

    let area = TextArea::new(&tab.edit)
        .width(None)
        .rows(28)
        .read_only(read_only)
        .return_inserts_newline(true)
        .scroll_bar_styled(ScrollBarStyle::from_kit(k))
        .on_edit(|s: &mut AppState| &mut s.current_tab_mut().edit)
        .build(k);

    root.child(
        col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .padding(16.0)
            .child(area),
    )
}
