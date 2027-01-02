# Product behavior

## Navigation

- Fixed top header: project switcher (any Git repo or folder), `Architecture · Patterns · Diff`, `Ctrl+K` Jump, and Settings.
- Project state is shared across all routes; no blocking first-run modal.

## Architecture (`/`)

One unified 3-level Macro → Meso → Micro zoom surface navigated by a single breadcrumb bar (`Esc` zooms out one level, `Ctrl+K` jumps anywhere, `Ctrl+J` opens the project Notes navigator):

- **Level 1 — System Blueprint (Macro):** supports **Graph** (2D topological dependency DAG with SVG wires that highlight callers/dependencies on hover), **Layers** (architectural layer lanes), and **Tree** (workspace/crate/directory hierarchy). Discovers Rust Cargo workspaces (including crate descriptions and cross-crate dependencies), JS/TS monorepos, Python, and Go packages.
- **Level 2 — Module X-Ray (Meso):** automatically partitions large crates/modules into clickable sub-modules when nested, shows every file's data shapes, method signatures, line counts, 1-line doc excerpts, and cross-file call links, plus inline module notes.
- **Level 3 — Calm Code Reader (Micro):** quiet **Method Dossier** above full-width Shiki code (author doc comment, traits, Inputs → Returns, clickable referenced types, numbered "What it does" steps), clickable in-text call identifiers unfolding quiet inline peek drawers, click-any-line-number inline notes (single line or `Shift+Click` range), symbol notes, File Outline + Trail on the left, and Callers / Callees / Entry-path trace on the right.
- **Notes Navigator (`Ctrl+J`):** searchable, tag-filterable (`insight`, `question`, `warning`, `todo`) drawer across all module, symbol, and line-range notes; clicking any note jumps straight to its exact module, symbol, or line.

## Patterns (`/patterns`)

- Searchable FTS5 list scoped to current project or all projects, with kind filters.
- Detail view shows problem, mechanism, consequence, tradeoff, and linked code pieces with **Open breakdown** / **Inspect**.
- Supports inline note editing (preserved across re-indexes), dismiss, and optional read-only Codex explanation with excerpt/byte preview before sending.

## Diff (`/diff`)

- `Commits` / `Working tree` switch lives inside the changes sidebar.
- Virtualized unified/split viewer, Shiki highlighting, viewed markers, Git history overlay, change map, and **Breakdown** jump back to `/`.
- Anchored file/selection review threads and optional read-only Codex explanations.

## Updates (`/settings` and global banner)

- Automatically checks `https://github.com/DecisionTroubles/Scope/releases/latest/download/latest.json` once the UI becomes visible (toggleable in Settings).
- Surfaces a non-intrusive top banner with **Update & restart**, download progress, **Releases ↗**, and **Later** dismiss.
- **Settings → Updates** displays the installed version, manual **Check for updates**, release notes preview, **Update & restart**, and a direct **GitHub Releases ↗** link.
