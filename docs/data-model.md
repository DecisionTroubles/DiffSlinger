# Data model

## Code index (`code_index.sqlite3`)

Single-version schema ([schema.sql](../src-tauri/src/services/index/schema.sql)):

- **Graph:** `projects`, `files` (SHA-256 digest, language, `mtime_ms`), `symbols` (functions, methods, components, commands, types, structs, enums, traits, modules), `pieces` (`guard`, `branch`, `await`, `ipc-invoke`, `call`, `state-write`, `error-handle`, `return`), `imports`, `edges` (`defines`, `imports`, `calls`, `crosses-boundary`, `implements` with explicit `resolved` / `ambiguous` / `external` / `unresolved` status).
- **Search:** `symbols_fts` and `patterns_fts` (SQLite FTS5).
- **Patterns:** `patterns`, `pattern_occurrences` (tracks `origin`, `status`, `user_edited`), `pattern_participants`.
- **Boards, reading memory & notes:** `boards`, `board_nodes`, `reading_marks`, and `code_notes` (multi-anchor `module` / `file` / `symbol` / `line` notes with `insight` / `question` / `warning` / `todo` tags, preserved across re-indexes by stable path/qualified-name/line keys).

## Diff & review threads

- **Review source:** `working-tree` or `commit`, rendered via the same unified/split row model.
- **Threads (pockets):** anchored to source + file (or line range), persisted in local storage.
