# Scope

Desktop tool for understanding codebases from macro to micro — workspace/crate dependency graphs, module X-ray, method dossiers, inline code peeks, multi-anchor navigable code notes, structural pattern detection, and fast local Git diff review.

## Features

- **Architecture (`/`)** — indexes TypeScript, TSX, JavaScript, Rust, Python, and Go into SQLite via `tree-sitter`, decomposes workspaces and crates into 2D dependency graphs, layer maps, and structure trees, drills into modules and method dossiers with inline call peeks, and persists tagged code notes across modules, symbols, and line ranges.
- **Patterns (`/patterns`)** — detects recurring structural patterns (post-await guards, IPC boundaries, error guards, shared hubs) linked directly to source symbols, with editable notes and optional Codex explanation.
- **Diff (`/diff`)** — virtualized unified/split diff review for working-tree changes and commit history, anchored review threads, and live watcher refresh.
- **In-app Updates** — checks GitHub Releases automatically when the window becomes visible (or manually from Settings) and installs signed updates cleanly with a restart.

## Run

```powershell
pnpm install --frozen-lockfile
pnpm tauri dev
```

## Verify & Build

```powershell
pnpm check
pnpm test
cargo test --manifest-path src-tauri/Cargo.toml --locked
pnpm exec tauri build --bundles nsis -- --locked
```

Docs live in [`docs/`](docs/README.md).
