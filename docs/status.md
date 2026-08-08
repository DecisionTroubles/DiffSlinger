# Implementation status

## Implemented

- Tauri 2 desktop shell with Rust command boundary.
- Solid UI with unified and split virtualized diff rendering.
- Collapsible changes sidebar and compact current-file thread rail.
- Contextual file/selection explanations, anchored conversations, follow-ups, and local persistence.
- Native Git working-tree inspection for tracked and untracked files.
- Lazy per-file diff loading and configurable context lines.
- Async Shiki highlighting in a Web Worker with per-language chunks and plain-text fallback.
- Native repository folder picker and configurable Neovim executable.
- Remembered recent repositories with automatic restore, switching, and removal.
- Explicit saved-project switcher with count, validated persistence entries, and visible empty state.
- Working-tree and commit-history switching, including root-commit diffs.
- Selectable agent-step and pull-request states with explicit empty-adapter messaging.
- RPC-only Neovim handoff without a visible Windows console.
- Settings route with diff, Neovim, AI-context, and editable hotkey sections.
- Compact commit identities that display the short hash and copy the full hash.
- Keyboard-first project opening with a direct add button and `Ctrl+O`.
- Forward and reverse source cycling with `Ctrl+Tab` and `Ctrl+Shift+Tab`.
- First-run AI-provider selection and configurable Codex CLI executable/model.
- Read-only Codex CLI explanations inside a 90% AI review workspace.
- Sanitized Markdown responses with structured typography and code blocks.
- Searchable global thread explorer separated from current-file navigation.
- Windows GUI-subsystem executable without an attached console window.
- Hidden Windows child-process boundary for Git, Codex, and Neovim; repository actions no longer create transient consoles.
- Flat dark visual system without shadows or gradients.
- Live native repository watching with state-preserving working-tree refresh.
- Provider-neutral, session-local edit-burst steps backed by isolated Git checkpoints.
- Larger core typography and persisted pointer/keyboard-resizable changes sidebar.
- Persisted live font-size control plus wrapped commit subjects and collapsible commit bodies.

## Deliberately pending

- Claude and Cursor explanation providers. Codex CLI is the first implemented provider.
- Exact provider turn provenance and pull-request remote resolution. Inferred edit-burst steps work now; provider adapters will add authoritative turn identity.
- SQLite migration for larger indexed multi-repository thread history. Current conversations use local application storage.
- Packaged-app performance benchmark suite described in [performance.md](performance.md).

## Verification baseline

- TypeScript strict check.
- Vitest unified-diff parser, language routing, source cycling, and real Shiki tokenization tests.
- Rust tracked/binary stat parser test.
- Rust untracked-file diff test.
- Rust old/new syntax-content payload regression test.
- Rust Codex request-size guard test.
- Vite production build.
- Tauri optimized release build.
- Browser runtime checks for rendering, split/unified switching, file-thread rail, global explorer, settings route, and clean console.
