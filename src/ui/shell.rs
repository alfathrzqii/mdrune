//! Top-level shell: SplitView (Sidebar + Main Pane), Tab strip, Toolbar, Zen mode.

use rune::{col, row, text, Cx, El};
use rune_kit::shell::{SidebarToggle, SplitView};
use rune_kit::{Button, ButtonVariant, ControlSize, Divider, Kit, TextInput};

use crate::io::IoCommand;
use crate::state::{AppState, ViewMode};
use crate::ui::{editor, find_bar, reader, sidebar, toolbar};

pub fn build_shell(state: &AppState, cx: &mut Cx<AppState>, k: &Kit) -> El {
    let main_surface = match state.current_tab().mode {
        ViewMode::Rendered => reader::build_reader(state, k),
        ViewMode::Edit => editor::build_editor(state, k, false),
        ViewMode::Raw => editor::build_editor(state, k, true),
    };

    if state.zen_mode {
        return col()
            .key("zen-root")
            .w_full()
            .h_full()
            .fill(k.c.page)
            .child(main_surface.grow(1.0).min_h(0.0));
    }

    let mut content_col = col()
        .key("main-content-col")
        .w_full()
        .h_full()
        .min_h(0.0)
        .fill(k.c.page)
        .child(build_tab_bar(state, k))
        .child(Divider::horizontal().build(k));

    if state.find.open {
        content_col = content_col
            .child(find_bar::build_find_bar(state, k))
            .child(Divider::horizontal().build(k));
    }

    if state.url_dialog_open {
        content_col = content_col
            .child(build_open_url_bar(state, k))
            .child(Divider::horizontal().build(k));
    }

    content_col = content_col
        .child(main_surface.grow(1.0).min_h(0.0))
        .child(Divider::horizontal().build(k))
        .child(build_status_bar(state, k));

    SplitView::new(content_col)
        .sidebar(
            &state.sidebar,
            |s: &mut AppState| &mut s.sidebar,
            sidebar::build_sidebar(state, k),
        )
        .toolbar(toolbar::build_toolbar(state, k))
        .titlebar_inset(cx.titlebar_inset())
        .frame_inset(8.0)
        .toolbar_in_panel()
        .sidebar_toggle(
            SidebarToggle::new()
                .size(ControlSize::Regular)
                .past_lights(16.0)
                .edge(18.0)
                .gap(4.0)
                .in_header(),
        )
        .reduced_motion(cx.is_reduced_motion())
        .build(k)
}

fn build_tab_bar(state: &AppState, k: &Kit) -> El {
    let mut strip = row()
        .key("tab-strip")
        .w_full()
        .gap(4.0)
        .px(12.0)
        .py(6.0)
        .center_y();

    for (idx, tab) in state.tabs.iter().enumerate() {
        let active = idx == state.active_tab;
        let label = tab.display_title();
        let tab_btn = Button::new(label)
            .control_size(ControlSize::Small)
            .variant(if active {
                ButtonVariant::Contrast
            } else {
                ButtonVariant::Ghost
            })
            .on_press(move |s: &mut AppState| s.switch_tab(idx))
            .build(k)
            .key(format!("tab-btn-{}", tab.id));

        let close_btn = Button::new("×")
            .control_size(ControlSize::Small)
            .variant(ButtonVariant::Ghost)
            .on_press(move |s: &mut AppState| s.close_tab(idx))
            .build(k)
            .key(format!("tab-close-{}", tab.id));

        strip = strip.child(
            row()
                .key(format!("tab-{}", tab.id))
                .gap(2.0)
                .center_y()
                .child(tab_btn)
                .child(close_btn),
        );
    }

    strip.child(
        Button::new("+")
            .control_size(ControlSize::Small)
            .variant(ButtonVariant::Ghost)
            .on_press(|s: &mut AppState| s.new_tab())
            .build(k)
            .key("tab-new"),
    )
}

fn build_open_url_bar(state: &AppState, k: &Kit) -> El {
    row()
        .key("open-url-bar")
        .w_full()
        .gap(8.0)
        .px(14.0)
        .py(8.0)
        .center_y()
        .child(
            TextInput::new(&state.url_edit)
                .placeholder("Paste GitHub, Gist, GitLab, Bitbucket, or raw .md URL…")
                .on_edit(|s: &mut AppState| &mut s.url_edit)
                .build(k)
                .grow(1.0),
        )
        .child(
            Button::new("Fetch")
                .control_size(ControlSize::Small)
                .variant(ButtonVariant::Contrast)
                .on_press(|s: &mut AppState| {
                    let url = s.url_edit.text.trim().to_string();
                    if !url.is_empty() {
                        s.io.send(IoCommand::FetchUrl(url));
                    }
                })
                .build(k)
                .key("url-fetch"),
        )
        .child(
            Button::new("Cancel")
                .control_size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut AppState| s.url_dialog_open = false)
                .build(k)
                .key("url-cancel"),
        )
}

fn build_status_bar(state: &AppState, k: &Kit) -> El {
    let tab = state.current_tab();
    let mode_label = match tab.mode {
        ViewMode::Rendered => "Rendered",
        ViewMode::Edit => "Edit",
        ViewMode::Raw => "Raw",
    };
    let notice = state.status_message.as_deref().unwrap_or(mode_label);
    let stats = format!(
        "{} words · {} min read · {:.0}%",
        tab.word_count,
        tab.read_minutes,
        state.reader.zoom * 100.0
    );

    row()
        .key("status-bar")
        .w_full()
        .px(14.0)
        .py(6.0)
        .justify_between()
        .center_y()
        .child(text(notice.to_owned()).font(k.ty.small).color(k.c.text_muted))
        .child(text(stats).font(k.ty.small).color(k.c.text_muted))
}
