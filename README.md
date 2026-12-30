# DiffSlinger

Desktop tool for breaking complex codebases into end-to-end execution flows, nested control-flow pieces, and synchronized source code — with local pattern detection and fast Git diff review.

## Features

- **Architecture (`/`)** — indexes TypeScript, TSX, JavaScript, and Rust into SQLite via `tree-sitter`, discovers cross-layer execution flows (including Tauri `invoke` ↔ Rust command IPC hops), and opens a split nested breakdown tree synced to Shiki-highlighted code.
- **Patterns (`/patterns`)** — detects recurring structural patterns (post-await guards, IPC boundaries, error guards, shared hubs) linked directly to source symbols, with editable notes and optional Codex explanation.
- **Diff (`/diff`)** — virtualized unified/split diff review for working-tree changes and commit history, anchored review threads, and live watcher refresh.
- **Quick jump** — `Ctrl+K` searches flows and symbols; `Esc` steps back; project switcher lives in the top header.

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
pnpm exec tauri build "--" --locked
```

Docs live in [`docs/`](docs/README.md).
