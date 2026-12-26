//! Navigation sidebar: Outline (TOC), Recent/Pinned Files, and Claude Code Plans.

use rune::{col, row, El};
use rune_kit::shell::{Sidebar, SidebarRow};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};

use crate::io::IoCommand;
use crate::state::{AppState, SidebarSectionTab};

pub fn build_sidebar(state: &AppState, k: &Kit) -> El {
    let switcher = row()
        .key("sidebar-tabs")
        .gap(4.0)
        .px(8.0)
        .py(6.0)
        .child(tab_btn(
            k,
            "sb-outline",
            "Outline",
            state.sidebar_section == SidebarSectionTab::Outline,
            |s| {
                s.sidebar_section = SidebarSectionTab::Outline;
                s.persist_config();
            },
        ))
        .child(tab_btn(
            k,
            "sb-files",
            "Files",
            state.sidebar_section == SidebarSectionTab::Files,
            |s| {
                s.sidebar_section = SidebarSectionTab::Files;
                s.persist_config();
            },
        ))
        .child(tab_btn(
            k,
            "sb-plans",
            "Plans",
            state.sidebar_section == SidebarSectionTab::Plans,
            |s| {
                s.sidebar_section = SidebarSectionTab::Plans;
                s.persist_config();
                s.io.send(IoCommand::ScanClaudePlans);
            },
        ));

    let list = match state.sidebar_section {
        SidebarSectionTab::Outline => build_outline(state, k),
        SidebarSectionTab::Files => build_files(state, k),
        SidebarSectionTab::Plans => build_plans(state, k),
    };

    col()
        .key("sidebar-root")
        .w_full()
        .h_full()
        .min_h(0.0)
        .child(switcher)
        .child(list.grow(1.0).min_h(0.0))
}

fn tab_btn(
    k: &Kit,
    key: &'static str,
    label: &'static str,
    active: bool,
    on_press: impl Fn(&mut AppState) + 'static,
) -> El {
    Button::new(label)
        .control_size(ControlSize::Small)
        .variant(if active {
            ButtonVariant::Contrast
        } else {
            ButtonVariant::Ghost
        })
        .on_press(on_press)
        .build(k)
        .key(key)
}

fn build_outline(state: &AppState, k: &Kit) -> El {
    let tab = state.current_tab();
    let mut sb = Sidebar::new().label("Outline").inset(0.0).row_gap(2.0);

    if tab.headings.is_empty() {
        sb = sb.child(
            SidebarRow::new("No headings")
                .height(30.0)
                .build(k)
                .key("outline-empty"),
        );
    } else {
        for (idx, h) in tab.headings.iter().enumerate() {
            let indent = "  ".repeat(h.level.saturating_sub(1) as usize);
            let label = format!("{indent}{}", h.text);
            sb = sb.child(
                SidebarRow::new(label)
                    .height(30.0)
                    .selected(idx == tab.active_heading_idx)
                    .on_select(move |s: &mut AppState, _| {
                        s.current_tab_mut().active_heading_idx = idx;
                    })
                    .build(k)
                    .key(format!("heading-{idx}")),
            );
        }
    }

    sb.build(k)
}

fn build_files(state: &AppState, k: &Kit) -> El {
    let mut sb = Sidebar::new()
        .label("Files")
        .inset(0.0)
        .row_gap(2.0)
        .header(
            SidebarRow::new("+ Pin Folder")
                .height(32.0)
                .on_select(|s: &mut AppState, _| s.io.send(IoCommand::PickFolderDialog))
                .build(k)
                .key("pin-folder"),
        );

    for (idx, path) in state.recent_files.iter().enumerate() {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.display().to_string());
        let target = path.clone();
        sb = sb.child(
            SidebarRow::new(name)
                .height(30.0)
                .on_select(move |s: &mut AppState, _| {
                    s.io.send(IoCommand::OpenFile(target.clone()));
                })
                .build(k)
                .key(format!("recent-{idx}")),
        );
    }

    for (idx, entry) in state.pinned_files.iter().enumerate() {
        let target = entry.path.clone();
        sb = sb.child(
            SidebarRow::new(entry.name.clone())
                .height(30.0)
                .on_select(move |s: &mut AppState, _| {
                    s.io.send(IoCommand::OpenFile(target.clone()));
                })
                .build(k)
                .key(format!("pinned-{idx}")),
        );
    }

    sb.build(k)
}

fn build_plans(state: &AppState, k: &Kit) -> El {
    let mut sb = Sidebar::new().label("Claude Plans").inset(0.0).row_gap(2.0);

    if state.claude_plans.is_empty() {
        sb = sb.child(
            SidebarRow::new("No ~/.claude/plans files")
                .height(30.0)
                .build(k)
                .key("plans-empty"),
        );
    } else {
        for (idx, entry) in state.claude_plans.iter().enumerate() {
            let target = entry.path.clone();
            sb = sb.child(
                SidebarRow::new(entry.name.clone())
                    .height(30.0)
                    .on_select(move |s: &mut AppState, _| {
                        s.io.send(IoCommand::OpenFile(target.clone()));
                    })
                    .build(k)
                    .key(format!("plan-{idx}")),
            );
        }
    }

    sb.build(k)
}
