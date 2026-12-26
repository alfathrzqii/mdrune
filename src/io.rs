//! Background I/O worker thread.
//! Keeps all filesystem, watcher, dialog, and HTTP operations off Rune's UI frame loop.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use crate::markdown_doc::{render_print_html, rewrite_to_raw_url};
use crate::state::{FileEntry, PersistedConfig};

#[derive(Debug)]
pub enum IoCommand {
    LoadConfig,
    SaveConfig(PersistedConfig),
    OpenFileDialog,
    PickFolderDialog,
    OpenFile(PathBuf),
    WatchFile(PathBuf),
    SaveFile {
        tab_id: u64,
        path: PathBuf,
        content: String,
    },
    SaveFileAsDialog {
        tab_id: u64,
        suggested_name: String,
        content: String,
    },
    FetchUrl(String),
    ScanClaudePlans,
    ScanPinnedFolder(PathBuf),
    ExportPrintHtml {
        title: String,
        markdown: String,
    },
}

#[derive(Debug)]
pub enum IoEvent {
    ConfigLoaded(PersistedConfig),
    FileOpened { path: PathBuf, content: String },
    FileReloaded { path: PathBuf, content: String },
    FileSaved { tab_id: u64, path: PathBuf },
    UrlFetched { url: String, title: String, content: String },
    ClaudePlansScanned(Vec<FileEntry>),
    PinnedFilesScanned(Vec<FileEntry>),
    FolderPinned(PathBuf),
    PrintHtmlExported(PathBuf),
    Error(String),
}

pub struct IoHandle {
    tx: Sender<IoCommand>,
    rx: Receiver<IoEvent>,
}

impl IoHandle {
    pub fn spawn() -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<IoCommand>();
        let (ev_tx, ev_rx) = mpsc::channel::<IoEvent>();

        thread::Builder::new()
            .name("mdrune-io".into())
            .spawn(move || run_worker(cmd_rx, ev_tx))
            .expect("failed to spawn mdrune-io worker thread");

        Self { tx: cmd_tx, rx: ev_rx }
    }

    pub fn send(&self, cmd: IoCommand) {
        let _ = self.tx.send(cmd);
    }

    pub fn try_recv(&self) -> Option<IoEvent> {
        self.rx.try_recv().ok()
    }
}

fn run_worker(cmd_rx: Receiver<IoCommand>, ev_tx: Sender<IoEvent>) {
    let watch_tx = ev_tx.clone();
    let mut watcher: Option<RecommendedWatcher> =
        notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            if let Ok(event) = res {
                if matches!(event.kind, EventKind::Modify(_) | EventKind::Create(_)) {
                    for path in event.paths {
                        if let Ok(content) = fs::read_to_string(&path) {
                            let _ = watch_tx.send(IoEvent::FileReloaded { path, content });
                        }
                    }
                }
            }
        })
        .ok();

    while let Ok(cmd) = cmd_rx.recv() {
        match cmd {
            IoCommand::LoadConfig => {
                if let Some(cfg) = load_config() {
                    let _ = ev_tx.send(IoEvent::ConfigLoaded(cfg));
                }
            }
            IoCommand::SaveConfig(cfg) => {
                let _ = save_config(&cfg);
            }
            IoCommand::OpenFileDialog => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Markdown", &["md", "markdown", "mdx", "txt"])
                    .pick_file()
                {
                    read_and_emit(path, &ev_tx);
                }
            }
            IoCommand::PickFolderDialog => {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    let _ = ev_tx.send(IoEvent::FolderPinned(folder));
                }
            }
            IoCommand::OpenFile(path) => {
                read_and_emit(path, &ev_tx);
            }
            IoCommand::WatchFile(path) => {
                if let Some(ref mut w) = watcher {
                    let _ = w.watch(&path, RecursiveMode::NonRecursive);
                }
            }
            IoCommand::SaveFile { tab_id, path, content } => match fs::write(&path, content) {
                Ok(()) => {
                    let _ = ev_tx.send(IoEvent::FileSaved { tab_id, path });
                }
                Err(e) => {
                    let _ = ev_tx.send(IoEvent::Error(format!("Save failed: {e}")));
                }
            },
            IoCommand::SaveFileAsDialog {
                tab_id,
                suggested_name,
                content,
            } => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(&suggested_name)
                    .add_filter("Markdown", &["md"])
                    .save_file()
                {
                    match fs::write(&path, content) {
                        Ok(()) => {
                            let _ = ev_tx.send(IoEvent::FileSaved { tab_id, path });
                        }
                        Err(e) => {
                            let _ = ev_tx.send(IoEvent::Error(format!("Save failed: {e}")));
                        }
                    }
                }
            }
            IoCommand::FetchUrl(input) => {
                let raw_url = rewrite_to_raw_url(&input);
                match ureq::get(&raw_url).call() {
                    Ok(mut resp) => match resp.body_mut().read_to_string() {
                        Ok(content) => {
                            let title = raw_url
                                .rsplit('/')
                                .next()
                                .filter(|s| !s.is_empty())
                                .unwrap_or("Remote.md")
                                .to_string();
                            let _ = ev_tx.send(IoEvent::UrlFetched {
                                url: raw_url,
                                title,
                                content,
                            });
                        }
                        Err(e) => {
                            let _ = ev_tx.send(IoEvent::Error(format!("Read URL failed: {e}")));
                        }
                    },
                    Err(e) => {
                        let _ = ev_tx.send(IoEvent::Error(format!("Fetch failed: {e}")));
                    }
                }
            }
            IoCommand::ScanClaudePlans => {
                let entries = scan_claude_plans();
                let _ = ev_tx.send(IoEvent::ClaudePlansScanned(entries));
            }
            IoCommand::ScanPinnedFolder(folder) => {
                let entries = scan_markdown_dir(&folder, 100);
                let _ = ev_tx.send(IoEvent::PinnedFilesScanned(entries));
            }
            IoCommand::ExportPrintHtml { title, markdown } => {
                let html = render_print_html(&title, &markdown);
                let out_path = std::env::temp_dir().join("mdrune-print.html");
                match fs::write(&out_path, html) {
                    Ok(()) => {
                        open_in_os_default(&out_path);
                        let _ = ev_tx.send(IoEvent::PrintHtmlExported(out_path));
                    }
                    Err(e) => {
                        let _ = ev_tx.send(IoEvent::Error(format!("Export failed: {e}")));
                    }
                }
            }
        }
    }
}

fn open_in_os_default(path: &Path) {
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(path).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open").arg(path).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd")
            .args(["/C", "start", ""])
            .arg(path)
            .spawn();
    }
}

fn read_and_emit(path: PathBuf, ev_tx: &Sender<IoEvent>) {
    match fs::read_to_string(&path) {
        Ok(content) => {
            let _ = ev_tx.send(IoEvent::FileOpened { path, content });
        }
        Err(e) => {
            let _ = ev_tx.send(IoEvent::Error(format!("Could not open {}: {e}", path.display())));
        }
    }
}

fn config_path() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("mdrune").join("config.json"))
}

fn load_config() -> Option<PersistedConfig> {
    let raw = fs::read_to_string(config_path()?).ok()?;
    serde_json::from_str(&raw).ok()
}

fn save_config(cfg: &PersistedConfig) -> std::io::Result<()> {
    if let Some(path) = config_path() {
        save_config_to_path(&path, cfg)?;
    }
    Ok(())
}

fn save_config_to_path(path: &Path, cfg: &PersistedConfig) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(cfg).unwrap_or_default();
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

fn scan_claude_plans() -> Vec<FileEntry> {
    let Some(home) = dirs::home_dir() else {
        return Vec::new();
    };
    scan_markdown_dir(&home.join(".claude").join("plans"), 50)
}

fn scan_markdown_dir(dir: &Path, limit: usize) -> Vec<FileEntry> {
    let Ok(read_dir) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut items: Vec<(std::time::SystemTime, FileEntry)> = Vec::new();
    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.is_file() && is_markdown_ext(&path) {
            let mtime = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            items.push((mtime, FileEntry { name, path }));
        }
    }
    items.sort_by(|a, b| b.0.cmp(&a.0));
    items.into_iter().take(limit).map(|(_, e)| e).collect()
}

fn is_markdown_ext(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .as_deref(),
        Some("md" | "markdown" | "mdx" | "mkd")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ThemeMode;

    #[test]
    fn atomic_config_save_and_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!("mdrune-cfg-test-{}", std::process::id()));
        let path = dir.join("config.json");
        let cfg = PersistedConfig {
            theme: ThemeMode::Dark,
            zen_mode: true,
            ..PersistedConfig::default()
        };
        save_config_to_path(&path, &cfg).expect("atomic save");
        assert!(!path.with_extension("json.tmp").exists());
        let raw = fs::read_to_string(&path).expect("read back");
        let parsed: PersistedConfig = serde_json::from_str(&raw).expect("parse");
        assert_eq!(parsed, cfg);
        let _ = fs::remove_dir_all(&dir);
    }
}
