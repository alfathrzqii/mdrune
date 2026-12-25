# MDRune — Agent Specification

## Goal
Native Rust + `anomalyco/rune` (`rev = "fe9b5cfd5409"`) rewrite of `vaibhav-kakde-in/mdhero`.

## Hard Rules
1. Never perform filesystem or network I/O on the UI thread; dispatch `IoCommand` to `IoWorker` and drain `IoEvent` in `poll`.
2. Return `true` from `poll` only when visible state changed (`math.changed() || poll_io()`).
3. Keep `.return_inserts_newline(true)` on `TextArea` so Return inserts newlines instead of submitting.
4. Preserve `-C target-feature=+crt-static` in `.cargo/config.toml` for Windows MSVC builds.
5. Verify UI changes with `cargo test` and headless snapshots (`--snap`, `--tree`).
