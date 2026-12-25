//! Modular Rune + rune-kit UI views for MDRune.

pub mod editor;
pub mod find_bar;
pub mod reader;
pub mod shell;
pub mod sidebar;
pub mod toolbar;

use rune::{Cx, El};
use rune_kit::Kit;

use crate::state::AppState;

pub fn view(state: &AppState, cx: &mut Cx<AppState>) -> El {
    let kit = Kit::neutral(state.theme.is_dark()).with_text_scale(state.reader.zoom);
    shell::build_shell(state, cx, &kit)
}
