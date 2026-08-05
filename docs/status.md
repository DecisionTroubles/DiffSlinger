# Implementation status

## Implemented

- Tauri 2 desktop shell with Rust command boundary.
- Solid UI with unified and split virtualized diff rendering.
- Collapsible changes sidebar and independently collapsible pocket tree.
- Line-selection pocket composer, anchored conversations, follow-ups, and local persistence.
- Native Git working-tree inspection for tracked and untracked files.
- Lazy per-file diff loading and configurable context lines.
- Async Shiki highlighting in a Web Worker with per-language chunks and plain-text fallback.
- Native repository folder picker and configurable Neovim executable.
- Settings route with diff, Neovim, AI-context, and editable hotkey sections.
- Flat dark visual system without shadows or gradients.

## Deliberately pending

- Codex/Claude/Cursor provider adapters and real explanation responses. MVP currently preserves the question and anchor, then reports that no provider is configured.
- Agent-step provenance capture, commit selector, and pull-request remote resolution. Core source model supports them; live picker currently activates working-tree review.
- SQLite migration for indexed multi-repository pocket search. Current conversations use local application storage.
- Packaged-app performance benchmark suite described in [performance.md](performance.md).

## Verification baseline

- TypeScript strict check.
- Vitest unified-diff parser, language routing, and real Shiki tokenization tests.
- Rust tracked/binary stat parser test.
- Rust untracked-file diff test.
- Rust old/new syntax-content payload regression test.
- Vite production build.
- Tauri optimized release build.
- Browser runtime checks for rendering, split/unified switching, panel collapse, pocket navigation, settings route, and clean console.
