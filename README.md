# MDRune

A native, GPU-rendered rewrite of [vaibhav-kakde-in/mdhero](https://github.com/vaibhav-kakde-in/mdhero) built in Rust with [anomalyco/rune](https://github.com/anomalyco/rune) (`rev = "fe9b5cfd5409"`) — no Tauri, no WebView, no Node.

## Screenshots

### Light & Dark Themes
| Light | Dark |
| :---: | :---: |
| ![MDRune Light](docs/preview-light.png) | ![MDRune Dark](docs/preview-dark.png) |

### Edit & Zen Modes
| Edit | Zen |
| :---: | :---: |
| ![MDRune Edit](docs/preview-edit.png) | ![MDRune Zen](docs/preview-zen.png) |

## Download

Prebuilt binaries for Windows (`x86_64`, `arm64`), macOS (`arm64`, `x86_64`), and Linux (`x86_64`) are available on [GitHub Releases](https://github.com/alfathrzqii/mdrune/releases/latest), accompanied by `SHA256SUMS.txt` and GitHub Artifact Attestations.

## Features

- **Native GPU Markdown**: CommonMark + GFM tables, 190-language syntax highlighting (`syntax`), native Mermaid diagrams (`mermaid`), and sandboxed LaTeX math (`math`, inline `$...$` and display `$$...$$`).
- **Reading, Editing & Raw Modes**: Switch between Rendered (`Cmd/Ctrl+E` to edit, `Cmd/Ctrl+U` for raw), with per-tab dirty indicators (`•`), inline formatting (`Cmd/Ctrl+B/I/Shift+X/K`), and Zen mode (`Cmd/Ctrl+Shift+F`).
- **Sidebar & Navigation**: Resizable `SplitView` with Outline (TOC), Recent Files, Pinned Folders, and auto-discovered Claude Code plans (`~/.claude/plans/`).
- **LLM & Web Workflows**: Paste mode (`Cmd/Ctrl+Shift+V`) auto-unescapes `\n` and strips outer markdown fences; Open URL auto-rewrites GitHub, Gist, GitLab, and Bitbucket blob links to raw Markdown.
- **Keyboard & Vim Keys**: `Cmd/Ctrl+O/T/W/E/U/S/F/P/1..9/0/+/-`, plus `j`/`k`/`d`/`u`/`gg`/`G`/`[`/`]`/`/`.
- **Zero Frame-Loop I/O**: All filesystem reads, saves, `notify` live reloads, native dialogs, and HTTP fetches run on a dedicated background worker thread.

## Benchmark vs MDHero

Measured on `ubuntu-latest` (`x86_64`) using a 606-line (16.1 KB) Markdown document:

| Metric | MDRune (`v0.1.0`) | MDHero (`v0.2.12`) |
| :--- | :---: | :---: |
| Binary / Package Size | `32.51 MB` (`16.01 MB` gzip) | `22.84 MB` bin / `8.21 MB` `.deb` / `82.41 MB` AppImage |
| Shared Libraries (`ldd`) | `5` | `122` |
| Peak RSS (Single Process) | `54.1 MB` median | `95.9 MB` (main process under `xvfb-run`) |
| Cold-to-Rendered PNG | `145.6 ms` median | — |

## Build & Verify

```bash
cargo test
cargo run -- README.md
cargo run -- --snap target/mdrune.png --size 1280x840
```
