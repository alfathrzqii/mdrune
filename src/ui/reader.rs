//! Rendered Markdown surface powered by `rune_kit::Markdown` (CommonMark, GFM, Mermaid, Math).

use rune::{col, El, ScrollSpec};
use rune_kit::{Kit, Markdown};

use crate::state::AppState;

pub fn build_reader(state: &AppState, k: &Kit) -> El {
    let tab = state.current_tab();

    let md = Markdown::new(tab.content())
        .scroll_wide(true)
        .selectable(true)
        .build(k);

    let article = col()
        .key(format!("reader-article-{}", tab.id))
        .w_full()
        .max_w(state.reader.max_width)
        .px(36.0)
        .py(28.0)
        .child(md);

    col()
        .key(format!("reader-scroll-{}", tab.id))
        .w_full()
        .h_full()
        .min_h(0.0)
        .items_center()
        .scroll(ScrollSpec { stick_bottom: false })
        .child(article)
}
