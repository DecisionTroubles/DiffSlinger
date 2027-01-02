# Architecture

DiffSlinger is a Tauri 2 desktop binary with two layers:

1. **Rust engine** (`src-tauri/src/services/`) — AST indexing (`tree-sitter` for TS/TSX/JS and Rust), SQLite + FTS5 persistence, Git commands, file watching, Codex CLI, and Neovim RPC. The indexer (`services/index/`) has no `tauri::` imports.
2. **Solid UI** (`src/`) — Architecture flows & split breakdown workspace, Patterns catalog, virtualized Diff viewer with a Shiki Web Worker, and Settings.

## Runtime flow

```text
project selected (header switcher, Git repo or ordinary folder)
  -> register_project + index_project scan & hash files (SHA-256)
  -> tree-sitter parses changed files into symbols, pieces, and imports
  -> resolver links calls and Tauri invoke() <-> #[tauri::command] edges
  -> pattern detectors populate patterns + FTS5 tables
  -> native watcher debounces file edits -> sync_project_paths (450 ms) & working-tree diff refresh (120 ms)
```

## Key modules

- `src-tauri/src/services/index/` — `schema.sql`, `scanner.rs`, `parser.rs`, `lang_ts.rs`, `lang_rust.rs`, `resolver.rs`, `boundary_tauri.rs`, `blueprint.rs`, `reader.rs`, `pathfinder.rs`, `flows.rs`, `patterns.rs`, `landscape.rs`, `boards.rs`, `queries.rs`, `db.rs`.
- `src-tauri/src/commands/` — thin IPC wrappers (`index.rs`, `repository.rs`, `explanation.rs`, `editor.rs`).
- `src/pages/` — `ArchitecturePage.tsx` (`/`), `PatternsPage.tsx` (`/patterns`), `ReviewPage.tsx` (`/diff`), `SettingsPage.tsx` (`/settings`).
- `src/components/architecture/` — `BlueprintView`, `ModuleXRayView`, `CalmCodeReader`, `InlinePeekDrawer`, `QuickJumpModal`.
- `src/features/explore/` — `architectureStore`, `exploreApi`, `snippetCache`.
- `src/features/project/` — shared active project path (`projectStore`).
- `src/features/review/` & `src/features/pockets/` — diff review, watcher sync, and anchored review threads.
