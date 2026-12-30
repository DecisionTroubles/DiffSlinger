# Product behavior

## Navigation

- Fixed top header: project switcher (any Git repo or folder), `Architecture · Patterns · Diff`, `Ctrl+K` Jump, and Settings.
- Project state is shared across all routes; no blocking first-run modal.

## Architecture (`/`)

- **Overview:** auto-discovered system flows traced from entry points through layers, IPC boundaries, and sinks (`SQLite`, `Git / OS`, `Filesystem`, `State`), filterable by All / IPC / Data & State / UI.
- **Split workspace:** clickable horizontal flow spine on top, nested control-flow breakdown tree on the left (with `← Called by`, `Calls into`, and one-click step-into buttons), and Shiki-highlighted source synced to hover/click on the right (plus **Open in Neovim**).
- **`Ctrl+K`:** instant search over system flows and symbols; `Esc` closes the modal or returns to overview.

## Patterns (`/patterns`)

- Searchable FTS5 list scoped to current project or all projects, with kind filters.
- Detail view shows problem, mechanism, consequence, tradeoff, and linked code pieces with **Open breakdown** / **Inspect**.
- Supports inline note editing (preserved across re-indexes), dismiss, and optional read-only Codex explanation with excerpt/byte preview before sending.

## Diff (`/diff`)

- `Commits` / `Working tree` switch lives inside the changes sidebar.
- Virtualized unified/split viewer, Shiki highlighting, viewed markers, Git history overlay, change map, and **Breakdown** jump back to `/`.
- Anchored file/selection review threads and optional read-only Codex explanations.
