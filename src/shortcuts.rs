//! Keyboard shortcut handler wired into Rune's `AppSpec::on_key`.

use rune::{KeyEvent, Tx};
use rune_kit::shell;

use crate::io::IoCommand;
use crate::markdown_doc::FormatKind;
use crate::state::{AppState, ViewMode};

pub fn on_key(state: &mut AppState, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    if shell::is_sidebar_toggle(ev) {
        state.sidebar.toggle();
        return true;
    }

    if ev.is_command('o') {
        state.io.send(IoCommand::OpenFileDialog);
        return true;
    }
    if ev.is_command('v') && ev.mods.shift {
        if let Ok(mut cb) = arboard::Clipboard::new() {
            if let Ok(text) = cb.get_text() {
                state.paste_markdown(&text);
            }
        }
        return true;
    }
    if ev.is_command('t') {
        state.new_tab();
        return true;
    }
    if ev.is_command('w') {
        let idx = state.active_tab;
        state.close_tab(idx);
        return true;
    }
    if ev.is_command('e') {
        state.toggle_edit_mode();
        return true;
    }
    if ev.is_command('u') {
        state.toggle_raw_mode();
        return true;
    }
    if ev.is_command('s') {
        state.save_active_tab();
        return true;
    }
    if ev.is_command('f') && ev.mods.shift {
        state.zen_mode = !state.zen_mode;
        state.persist_config();
        return true;
    }
    if ev.is_command('f') {
        state.find.open = !state.find.open;
        if state.find.open {
            let text = state.current_tab().content().to_string();
            state.find.recompute(&text);
        }
        return true;
    }
    if ev.is_command('p') {
        let tab = state.current_tab();
        state.io.send(IoCommand::ExportPrintHtml {
            title: tab.title.clone(),
            markdown: tab.content().to_string(),
        });
        return true;
    }
    if ev.is_command('b') && state.current_tab().mode == ViewMode::Edit {
        state.current_tab_mut().format_selection(FormatKind::Bold);
        return true;
    }
    if ev.is_command('i') && state.current_tab().mode == ViewMode::Edit {
        state.current_tab_mut().format_selection(FormatKind::Italic);
        return true;
    }
    if ev.is_command('x') && ev.mods.shift && state.current_tab().mode == ViewMode::Edit {
        state.current_tab_mut().format_selection(FormatKind::Strikethrough);
        return true;
    }
    if ev.is_command('k') && state.current_tab().mode == ViewMode::Edit {
        state.current_tab_mut().format_selection(FormatKind::Link);
        return true;
    }
    if ev.is_command('=') || ev.is_command('+') {
        state.zoom_in();
        return true;
    }
    if ev.is_command('-') {
        state.zoom_out();
        return true;
    }
    if ev.is_command('0') {
        state.zoom_reset();
        return true;
    }

    for (idx, digit) in ('1'..='9').enumerate() {
        if ev.is_command(digit) {
            state.switch_tab(idx);
            return true;
        }
    }

    false
}
