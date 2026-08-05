# Architecture

## System shape

DiffSlinger is one desktop binary with two strict layers:

1. **Rust engine** owns Git processes, repository access, diff parsing, filesystem watching, persistence, and Neovim launch/RPC.
2. **Solid UI** owns navigation, presentation, selection, pocket conversations, settings, and keyboard interactions.

The UI never shells out. Rust never owns visual state.

## Runtime flow

```text
source selected
  -> recent repository store restores last successful path
  -> source controller resolves working tree, commit, or adapter state
  -> Rust returns file names and stats
  -> UI paints navigation
  -> selected file requests its diff
  -> Rust returns diff plus bounded old/new UTF-8 content
  -> UI renders plain viewport rows immediately
  -> Shiki worker lazily loads one grammar and applies line tokens
  -> adjacent files prefetch during idle time
```

AI explanation is a separate flow:

```text
line selection
  -> local pocket is saved immediately
  -> context builder resolves anchored code
  -> provider request runs asynchronously
  -> response appends to conversation
```

Provider latency or failure cannot block reviewing.

## Modules

- `src/app` — application routing and global shortcuts.
- `src/components` — small visual components grouped by feature.
- `src/features/review` — review state and source selection.
- `src/features/repositories` — bounded recent-repository persistence and removal.
- `src/features/syntax` — lazy worker highlighting, grammar routing, and token cache.
- `src/features/pockets` — anchors and conversations.
- `src/features/settings` — user-configurable behavior and hotkeys.
- `src/lib` — deterministic parsers and utilities.
- `src-tauri/src/commands` — narrow IPC boundary.
- `src-tauri/src/services` — Git and operating-system behavior.
- `src-tauri/src/domain` — serializable domain types.

## IPC rules

- Commands return domain data, never rendered HTML.
- Large diffs are requested per file; future large-file work uses row windows.
- Syntax source payloads are capped at 1 MB per side; binary and oversized files stay plain.
- Paths remain absolute only inside Rust. UI receives display-safe repository-relative paths.
- Every command returns actionable error text.
- Commit history is native Git data; root commits compare against Git's empty tree.
- Neovim handoff is RPC-only: a hidden helper connects to a configured existing server.
