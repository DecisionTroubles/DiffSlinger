# Implementation status

## Implemented

- Pure-Rust, Tauri-free `tree-sitter` indexer for TypeScript, TSX, JavaScript, Rust, Python, and Go backed by SQLite + FTS5 (`code_index.sqlite3`).
- Incremental SHA-256 re-indexing and debounced watcher sync (`sync_project_paths`).
- Tauri `invoke(...)` ↔ `#[tauri::command]` cross-boundary edge linking.
- Unified 3-level Macro → Meso → Micro codebase reader (`/`): single breadcrumb zoom bar (`Esc` zooms out, `Ctrl+K` jumps anywhere), auto-unwrapped architectural System Blueprint with live hover-dependency & sink highlighting, Module X-Ray showing every file's types/functions/calls, and a calm full-width Shiki Code Reader with clickable in-text call identifiers that unfold quiet inline peek drawers plus File Outline, Trail, Callers/Callees, upstream entry-path tracing, and persisted SQLite reading memory (`reading_marks`).
- `Ctrl+K` quick jump modal and header project switcher (supports Git repos and ordinary folders).
- Deterministic AST pattern detectors (`stale-async-guard`, `ipc-command-boundary`, `guarded-error-boundary`, `shared-architectural-hub`) with `/patterns` UI, editable notes, dismiss, and optional Codex explanation.
- Clean diff review (`/diff`) for commits and working tree with unified/split rendering, live refresh, anchored review threads, and Neovim RPC handoff.
- Windows hidden-process boundary for Git, Codex, and Neovim.
- Windows per-user NSIS installer (`Scope_*_x64-setup.exe`), signed in-app updater (`tauri-plugin-updater` + `tauri-plugin-process`) with automatic visibility-based checks and Settings controls, and GitHub Actions CI/Release pipelines using `kunobi-ninja/kache-action` and `rust-lld`.

## Out of scope

- Inferred agent edit-burst steps and temporary-index checkpoints.
- Hardcoded walkthrough demos and folder-box landscape map.

## Pending

- Additional language adapters (e.g., Python, Go).
- Diff hunk → touched symbol impact links.
- Updating pre-existing dependency advisories reported by `pnpm audit` and `cargo audit` (including yanked `serde 1.0.229` and vulnerable `seroval`/`dompurify`/`libsqlite3-sys`/`serde_json`/`url`/`cookie`).

## Verification

- `pnpm check` (`tsc -b`): clean
- `pnpm test` (Vitest): 16 files / 39 tests passed
- `pnpm build` (Vite): succeeded
- `cargo test --locked`: 11/11 tests passed, 0 warnings
- `cargo fmt --check`: clean
