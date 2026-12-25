# MDRune

A native, GPU-rendered rewrite of [vaibhav-kakde-in/mdhero](https://github.com/vaibhav-kakde-in/mdhero) built in Rust with [anomalyco/rune](https://github.com/anomalyco/rune) (`rev = "fe9b5cfd5409"`) — no Tauri, no WebView, no Node.

## Features

- **Native GPU Markdown**: CommonMark + GFM tables, 190-language syntax highlighting (`syntax`), native Mermaid diagrams (`mermaid`), and sandboxed LaTeX math (`math`, inline `$...$` and display `$$...$$`).
- **Reading, Editing & Raw Modes**: Switch between Rendered (`Cmd/Ctrl+E` to edit, `Cmd/Ctrl+U` for raw), with per-tab dirty indicators (`•`), inline formatting (`Cmd/Ctrl+B/I/Shift+X/K`), and Zen mode (`Cmd/Ctrl+Shift+F`).
- **Sidebar & Navigation**: Resizable `SplitView` with Outline (TOC), Recent Files, Pinned Folders, and auto-discovered Claude Code plans (`~/.claude/plans/`).
- **LLM & Web Workflows**: Paste mode (`Cmd/Ctrl+Shift+V`) auto-unescapes `\n` and strips outer markdown fences; Open URL auto-rewrites GitHub, Gist, GitLab, and Bitbucket blob links to raw Markdown.
- **Keyboard & Vim Keys**: `Cmd/Ctrl+O/T/W/E/U/S/F/P/1..9/0/+/-`, plus `j`/`k`/`d`/`u`/`gg`/`G`/`[`/`]`/`/`.
- **Zero Frame-Loop I/O**: All filesystem reads, saves, `notify` live reloads, native dialogs, and HTTP fetches run on a dedicated background worker thread.

## Build & Verify

```bash
cargo test
cargo run -- README.md
cargo run -- --snap target/mdrune.png --size 1280x840
```
