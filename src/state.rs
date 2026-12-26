//! Core application state for MDRune.

use std::ops::Range;
use std::path::PathBuf;

use rune::TextEdit;
use rune_kit::math;
use rune_kit::shell::PaneState;
use serde::{Deserialize, Serialize};

use crate::markdown_doc::{
    apply_inline_format, extract_headings, find_all_matches, strip_utf8_bom, unescape_llm_paste,
    word_count_and_read_minutes, FormatKind, Heading,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewMode {
    Rendered,
    Edit,
    Raw,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
}

impl ThemeMode {
    pub fn is_dark(self) -> bool {
        matches!(self, ThemeMode::Dark)
    }

    pub fn toggle(self) -> Self {
        match self {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SidebarSectionTab {
    #[default]
    Outline,
    Files,
    Plans,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReaderSettings {
    pub max_width: f32,
    pub zoom: f32,
}

impl Default for ReaderSettings {
    fn default() -> Self {
        Self {
            max_width: 760.0,
            zoom: 1.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabSource {
    Welcome,
    LocalFile(PathBuf),
    RemoteUrl(String),
    Pasted,
}

pub struct Tab {
    pub id: u64,
    pub title: String,
    pub source: TabSource,
    pub edit: TextEdit,
    pub saved_content: String,
    pub mode: ViewMode,
    pub headings: Vec<Heading>,
    pub active_heading_idx: usize,
    pub word_count: usize,
    pub read_minutes: usize,
}

impl Tab {
    pub fn welcome(id: u64) -> Self {
        Self::from_source(id, "Welcome".into(), TabSource::Welcome, WELCOME_MARKDOWN.into())
    }

    pub fn from_source(id: u64, title: String, source: TabSource, raw: String) -> Self {
        let clean = strip_utf8_bom(&raw).to_string();
        let headings = extract_headings(&clean);
        let (word_count, read_minutes) = word_count_and_read_minutes(&clean);
        Self {
            id,
            title,
            source,
            saved_content: clean.clone(),
            edit: TextEdit::new(clean),
            mode: ViewMode::Rendered,
            headings,
            active_heading_idx: 0,
            word_count,
            read_minutes,
        }
    }

    pub fn content(&self) -> &str {
        &self.edit.text
    }

    pub fn is_dirty(&self) -> bool {
        self.edit.text != self.saved_content
    }

    pub fn display_title(&self) -> String {
        if self.is_dirty() {
            format!("• {}", self.title)
        } else {
            self.title.clone()
        }
    }

    pub fn apply_external_reload(&mut self, disk_content: String) {
        if self.is_dirty() {
            return;
        }
        let clean = strip_utf8_bom(&disk_content).to_string();
        self.saved_content = clean.clone();
        self.edit = TextEdit::new(clean);
        self.recompute_metadata();
    }

    pub fn mark_saved(&mut self) {
        self.saved_content = self.edit.text.clone();
    }

    pub fn format_selection(&mut self, kind: FormatKind) {
        if self.mode != ViewMode::Edit {
            return;
        }
        let (a, b) = self.edit.range();
        let (updated, new_sel) = apply_inline_format(&self.edit.text, a..b, kind);
        self.edit = TextEdit::new(updated);
        self.edit.set_caret(new_sel.end);
        self.recompute_metadata();
    }

    pub fn recompute_metadata(&mut self) {
        self.headings = extract_headings(&self.edit.text);
        let (words, mins) = word_count_and_read_minutes(&self.edit.text);
        self.word_count = words;
        self.read_minutes = mins;
        if self.active_heading_idx >= self.headings.len() {
            self.active_heading_idx = 0;
        }
    }
}

pub struct FindState {
    pub open: bool,
    pub edit: TextEdit,
    pub case_sensitive: bool,
    pub matches: Vec<Range<usize>>,
    pub active_match: usize,
}

impl Default for FindState {
    fn default() -> Self {
        Self {
            open: false,
            edit: TextEdit::new(""),
            case_sensitive: false,
            matches: Vec::new(),
            active_match: 0,
        }
    }
}

impl FindState {
    pub fn recompute(&mut self, haystack: &str) {
        self.matches = find_all_matches(haystack, &self.edit.text, self.case_sensitive);
        if self.matches.is_empty() || self.active_match >= self.matches.len() {
            self.active_match = 0;
        }
    }

    pub fn next_match(&mut self) {
        if !self.matches.is_empty() {
            self.active_match = (self.active_match + 1) % self.matches.len();
        }
    }

    pub fn prev_match(&mut self) {
        if !self.matches.is_empty() {
            self.active_match = if self.active_match == 0 {
                self.matches.len() - 1
            } else {
                self.active_match - 1
            };
        }
    }
}

fn default_sidebar_width() -> f32 {
    264.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PersistedConfig {
    pub theme: ThemeMode,
    pub reader: ReaderSettings,
    pub recent_files: Vec<PathBuf>,
    pub pinned_folders: Vec<PathBuf>,
    pub sidebar_section: SidebarSectionTab,
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: f32,
    pub zen_mode: bool,
    pub open_files: Vec<PathBuf>,
    pub active_file: Option<PathBuf>,
}

impl Default for PersistedConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Light,
            reader: ReaderSettings::default(),
            recent_files: Vec::new(),
            pinned_folders: Vec::new(),
            sidebar_section: SidebarSectionTab::Outline,
            sidebar_width: default_sidebar_width(),
            zen_mode: false,
            open_files: Vec::new(),
            active_file: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
}

pub struct AppState {
    pub tabs: Vec<Tab>,
    pub active_tab: usize,
    pub next_tab_id: u64,

    pub theme: ThemeMode,
    pub reader: ReaderSettings,
    pub zen_mode: bool,
    pub scene_override: bool,
    pub has_startup_files: bool,
    pub pending_active_file: Option<PathBuf>,

    pub sidebar: PaneState,
    pub sidebar_section: SidebarSectionTab,
    pub url_dialog_open: bool,
    pub url_edit: TextEdit,

    pub find: FindState,
    pub pending_vim_g: bool,

    pub recent_files: Vec<PathBuf>,
    pub pinned_folders: Vec<PathBuf>,
    pub pinned_files: Vec<FileEntry>,
    pub claude_plans: Vec<FileEntry>,

    pub status_message: Option<String>,
    pub math: math::Client,
    pub io: crate::io::IoHandle,
}

impl AppState {
    pub fn new(
        io: crate::io::IoHandle,
        startup_files: Vec<PathBuf>,
        startup_dirs: Vec<PathBuf>,
    ) -> Self {
        let has_startup_files = !startup_files.is_empty();
        let initial_section = if !startup_dirs.is_empty() {
            SidebarSectionTab::Files
        } else {
            SidebarSectionTab::Outline
        };

        let mut state = Self {
            tabs: vec![Tab::welcome(1)],
            active_tab: 0,
            next_tab_id: 2,
            theme: ThemeMode::Light,
            reader: ReaderSettings::default(),
            zen_mode: false,
            scene_override: false,
            has_startup_files,
            pending_active_file: None,
            sidebar: PaneState::new(default_sidebar_width()).range(180.0, 480.0),
            sidebar_section: initial_section,
            url_dialog_open: false,
            url_edit: TextEdit::new(""),
            find: FindState::default(),
            pending_vim_g: false,
            recent_files: Vec::new(),
            pinned_folders: Vec::new(),
            pinned_files: Vec::new(),
            claude_plans: Vec::new(),
            status_message: None,
            math: math::Client::default(),
            io,
        };

        state.io.send(crate::io::IoCommand::LoadConfig);
        state.io.send(crate::io::IoCommand::ScanClaudePlans);
        for dir in startup_dirs {
            if !state.pinned_folders.contains(&dir) {
                state.pinned_folders.push(dir.clone());
            }
            state.io.send(crate::io::IoCommand::ScanPinnedFolder(dir));
        }
        for path in startup_files {
            state.io.send(crate::io::IoCommand::OpenFile(path));
        }
        state
    }

    pub fn current_tab(&self) -> &Tab {
        &self.tabs[self.active_tab.min(self.tabs.len().saturating_sub(1))]
    }

    pub fn current_tab_mut(&mut self) -> &mut Tab {
        let idx = self.active_tab.min(self.tabs.len().saturating_sub(1));
        &mut self.tabs[idx]
    }

    pub fn new_tab(&mut self) {
        let id = self.alloc_tab_id();
        self.tabs.push(Tab::welcome(id));
        self.active_tab = self.tabs.len() - 1;
    }

    pub fn open_tab(&mut self, title: String, source: TabSource, content: String) {
        if let TabSource::LocalFile(ref path) = source {
            if let Some(pos) = self
                .tabs
                .iter()
                .position(|t| matches!(&t.source, TabSource::LocalFile(p) if p == path))
            {
                self.active_tab = pos;
                return;
            }
        }

        let id = self.alloc_tab_id();
        let tab = Tab::from_source(id, title, source, content);
        if self.tabs.len() == 1 && matches!(self.tabs[0].source, TabSource::Welcome) {
            self.tabs[0] = tab;
            self.active_tab = 0;
        } else {
            self.tabs.push(tab);
            self.active_tab = self.tabs.len() - 1;
        }
        if self.find.open {
            let text = self.current_tab().content().to_string();
            self.find.recompute(&text);
        }
    }

    pub fn close_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        if self.tabs.len() == 1 {
            let id = self.alloc_tab_id();
            self.tabs[0] = Tab::welcome(id);
            self.active_tab = 0;
            self.persist_config();
            return;
        }
        self.tabs.remove(index);
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
        self.persist_config();
    }

    pub fn switch_tab(&mut self, index: usize) {
        if index < self.tabs.len() {
            self.active_tab = index;
            if self.find.open {
                let text = self.current_tab().content().to_string();
                self.find.recompute(&text);
            }
            self.persist_config();
        }
    }

    pub fn toggle_edit_mode(&mut self) {
        let tab = self.current_tab_mut();
        tab.mode = match tab.mode {
            ViewMode::Edit => {
                tab.recompute_metadata();
                ViewMode::Rendered
            }
            ViewMode::Rendered | ViewMode::Raw => ViewMode::Edit,
        };
    }

    pub fn toggle_raw_mode(&mut self) {
        let tab = self.current_tab_mut();
        tab.mode = match tab.mode {
            ViewMode::Raw => ViewMode::Rendered,
            ViewMode::Rendered | ViewMode::Edit => {
                tab.recompute_metadata();
                ViewMode::Raw
            }
        };
    }

    pub fn paste_markdown(&mut self, raw_clipboard: &str) {
        let cleaned = unescape_llm_paste(raw_clipboard);
        self.open_tab("Pasted Markdown".into(), TabSource::Pasted, cleaned);
        self.status_message = Some("Rendered pasted Markdown".into());
    }

    pub fn save_active_tab(&mut self) {
        let tab = self.current_tab();
        match &tab.source {
            TabSource::LocalFile(path) => {
                self.io.send(crate::io::IoCommand::SaveFile {
                    tab_id: tab.id,
                    path: path.clone(),
                    content: tab.content().to_string(),
                });
            }
            _ => {
                self.io.send(crate::io::IoCommand::SaveFileAsDialog {
                    tab_id: tab.id,
                    suggested_name: format!("{}.md", tab.title),
                    content: tab.content().to_string(),
                });
            }
        }
    }

    pub fn zoom_in(&mut self) {
        self.reader.zoom = (self.reader.zoom + 0.1).min(2.0);
        self.persist_config();
    }

    pub fn zoom_out(&mut self) {
        self.reader.zoom = (self.reader.zoom - 0.1).max(0.7);
        self.persist_config();
    }

    pub fn zoom_reset(&mut self) {
        self.reader.zoom = 1.0;
        self.persist_config();
    }

    pub fn jump_heading_delta(&mut self, delta: isize) {
        let tab = self.current_tab_mut();
        if tab.headings.is_empty() {
            return;
        }
        let len = tab.headings.len() as isize;
        tab.active_heading_idx = (tab.active_heading_idx as isize + delta).clamp(0, len - 1) as usize;
    }

    pub fn snapshot_config(&self) -> PersistedConfig {
        let open_files: Vec<PathBuf> = self
            .tabs
            .iter()
            .filter_map(|t| match &t.source {
                TabSource::LocalFile(p) => Some(p.clone()),
                _ => None,
            })
            .collect();
        let active_file = match &self.current_tab().source {
            TabSource::LocalFile(p) => Some(p.clone()),
            _ => None,
        };
        PersistedConfig {
            theme: self.theme,
            reader: self.reader.clone(),
            recent_files: self.recent_files.clone(),
            pinned_folders: self.pinned_folders.clone(),
            sidebar_section: self.sidebar_section,
            sidebar_width: default_sidebar_width(),
            zen_mode: self.zen_mode,
            open_files,
            active_file,
        }
    }

    pub fn persist_config(&self) {
        if self.scene_override {
            return;
        }
        self.io.send(crate::io::IoCommand::SaveConfig(self.snapshot_config()));
    }

    pub fn poll_io(&mut self) -> bool {
        let mut changed = false;
        while let Some(ev) = self.io.try_recv() {
            changed = true;
            match ev {
                crate::io::IoEvent::ConfigLoaded(cfg) => {
                    if !self.scene_override {
                        self.theme = cfg.theme;
                        self.zen_mode = cfg.zen_mode;
                        self.sidebar_section = cfg.sidebar_section;
                    }
                    self.reader = cfg.reader;
                    self.sidebar =
                        PaneState::new(cfg.sidebar_width.clamp(180.0, 480.0)).range(180.0, 480.0);
                    self.recent_files = cfg.recent_files;
                    for folder in cfg.pinned_folders {
                        if !self.pinned_folders.contains(&folder) {
                            self.pinned_folders.push(folder.clone());
                        }
                        self.io.send(crate::io::IoCommand::ScanPinnedFolder(folder));
                    }
                    if !self.has_startup_files && !self.scene_override && !cfg.open_files.is_empty() {
                        self.pending_active_file = cfg.active_file;
                        for path in cfg.open_files {
                            if path.is_file() {
                                self.io.send(crate::io::IoCommand::OpenFile(path));
                            }
                        }
                    }
                }
                crate::io::IoEvent::FileOpened { path, content } => {
                    let title = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "Untitled.md".into());
                    self.push_recent(path.clone());
                    self.open_tab(title, TabSource::LocalFile(path.clone()), content);
                    if let Some(ref target) = self.pending_active_file {
                        if let Some(pos) = self.tabs.iter().position(
                            |t| matches!(&t.source, TabSource::LocalFile(p) if p == target),
                        ) {
                            self.active_tab = pos;
                            self.pending_active_file = None;
                        }
                    }
                    self.io.send(crate::io::IoCommand::WatchFile(path));
                    self.persist_config();
                }
                crate::io::IoEvent::FileReloaded { path, content } => {
                    for tab in &mut self.tabs {
                        if matches!(&tab.source, TabSource::LocalFile(p) if p == &path) {
                            tab.apply_external_reload(content.clone());
                        }
                    }
                }
                crate::io::IoEvent::FileSaved { tab_id, path } => {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.title = path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| tab.title.clone());
                        tab.source = TabSource::LocalFile(path.clone());
                        tab.mark_saved();
                    }
                    self.push_recent(path);
                    self.status_message = Some("Saved".into());
                    self.persist_config();
                }
                crate::io::IoEvent::UrlFetched { url, title, content } => {
                    self.open_tab(title, TabSource::RemoteUrl(url), content);
                    self.url_dialog_open = false;
                    self.status_message = Some("Loaded remote Markdown".into());
                }
                crate::io::IoEvent::ClaudePlansScanned(entries) => {
                    self.claude_plans = entries;
                }
                crate::io::IoEvent::PinnedFilesScanned(entries) => {
                    self.pinned_files = entries;
                }
                crate::io::IoEvent::FolderPinned(folder) => {
                    if !self.pinned_folders.contains(&folder) {
                        self.pinned_folders.push(folder.clone());
                        self.persist_config();
                    }
                    self.io.send(crate::io::IoCommand::ScanPinnedFolder(folder));
                }
                crate::io::IoEvent::PrintHtmlExported(path) => {
                    self.status_message = Some(format!("Opened print preview: {}", path.display()));
                }
                crate::io::IoEvent::Error(msg) => {
                    self.status_message = Some(msg);
                }
            }
        }
        changed
    }

    fn push_recent(&mut self, path: PathBuf) {
        self.recent_files.retain(|p| p != &path);
        self.recent_files.insert(0, path);
        self.recent_files.truncate(20);
    }

    fn alloc_tab_id(&mut self) -> u64 {
        let id = self.next_tab_id;
        self.next_tab_id += 1;
        id
    }
}

const WELCOME_MARKDOWN: &str = r#"# MDRune

A local-first, GPU-rendered Markdown reader and lightweight editor built with **anomalyco/rune**.

## Capabilities

- [x] Native GPU layout, typography, and 120 Hz scrolling (zero WebView)
- [x] CommonMark + GFM tables + 190-language syntax highlighting
- [x] Native Mermaid diagrams and LaTeX math: $e^{i\pi} + 1 = 0$
- [x] Auto-discovers `~/.claude/plans/` and live-reloads files on disk

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Cmd/Ctrl + O` | Open local `.md` file |
| `Cmd/Ctrl + Shift + V` | Paste LLM Markdown (auto-unescapes `\n`) |
| `Cmd/Ctrl + E` | Toggle Edit mode |
| `Cmd/Ctrl + U` | Toggle Raw source view |
| `Cmd/Ctrl + F` | Find in document |
| `Cmd/Ctrl + Shift + F` | Zen reading mode |
| `Cmd/Ctrl + P` | Export print-ready HTML / PDF |

```mermaid
flowchart LR
  MD[Markdown File] --> R[rune-kit Markdown]
  R --> GPU[Native GPU Frame]
```
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persisted_config_upgrades_legacy_v010_json() {
        let legacy = r#"{
            "theme": "Dark",
            "reader": { "max_width": 820.0, "zoom": 1.2 },
            "recent_files": ["/tmp/a.md"],
            "pinned_folders": ["/tmp/docs"]
        }"#;
        let cfg: PersistedConfig = serde_json::from_str(legacy).expect("legacy config parses");
        assert_eq!(cfg.theme, ThemeMode::Dark);
        assert_eq!(cfg.reader.max_width, 820.0);
        assert_eq!(cfg.reader.zoom, 1.2);
        assert_eq!(cfg.sidebar_section, SidebarSectionTab::Outline);
        assert_eq!(cfg.sidebar_width, 264.0);
        assert!(!cfg.zen_mode);
        assert!(cfg.open_files.is_empty());
        assert!(cfg.active_file.is_none());
    }

    #[test]
    fn persisted_config_roundtrips_session_fields() {
        let cfg = PersistedConfig {
            theme: ThemeMode::Dark,
            reader: ReaderSettings {
                max_width: 720.0,
                zoom: 1.1,
            },
            recent_files: vec![PathBuf::from("/tmp/notes.md")],
            pinned_folders: vec![PathBuf::from("/tmp/wiki")],
            sidebar_section: SidebarSectionTab::Files,
            sidebar_width: 310.0,
            zen_mode: true,
            open_files: vec![PathBuf::from("/tmp/a.md"), PathBuf::from("/tmp/b.md")],
            active_file: Some(PathBuf::from("/tmp/b.md")),
        };
        let json = serde_json::to_string(&cfg).expect("serialize");
        let back: PersistedConfig = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, cfg);
    }
}
