# Implementation status

## Implemented

- Pure-Rust, Tauri-free `tree-sitter` indexer for TS/TSX/JS and Rust backed by SQLite + FTS5 (`code_index.sqlite3`).
- Incremental SHA-256 re-indexing and debounced watcher sync (`sync_project_paths`).
- Tauri `invoke(...)` ↔ `#[tauri::command]` cross-boundary edge linking.
- Auto-discovered system flows and nested control-flow breakdown tree synced to Shiki-highlighted code (`/`).
- `Ctrl+K` quick jump modal and header project switcher (supports Git repos and ordinary folders).
- Deterministic AST pattern detectors (`stale-async-guard`, `ipc-command-boundary`, `guarded-error-boundary`, `shared-architectural-hub`) with `/patterns` UI, editable notes, dismiss, and optional Codex explanation.
- Clean diff review (`/diff`) for commits and working tree with unified/split rendering, live refresh, anchored review threads, and Neovim RPC handoff.
- Windows hidden-process boundary for Git, Codex, and Neovim.
- Standalone release executable built at `src-tauri/target/release/diffslinger.exe`.

## Out of scope

- Inferred agent edit-burst steps and temporary-index checkpoints.
- Hardcoded walkthrough demos and folder-box landscape map.

## Pending

- Additional language adapters (e.g., Python, Go).
- Diff hunk → touched symbol impact links.
- Updating pre-existing dependency advisories reported by `pnpm audit` and `cargo audit` (including yanked `serde 1.0.229` and vulnerable `seroval`/`dompurify`/`libsqlite3-sys`/`serde_json`/`url`/`cookie`).

## Verification

- `pnpm check` (`tsc -b`): clean
- `pnpm test` (Vitest): 13 files / 30 tests passed
- `cargo test --locked`: 9/9 tests passed, 0 warnings
- `pnpm exec tauri build "--" --locked`: succeeded
