# Data model

## Review source

`agent-step`, `commit`, `pull-request`, and `working-tree` all resolve to a before/after snapshot pair. UI behavior remains source-independent.

## Diff

A file diff contains metadata plus ordered rows. Each row has old/new line numbers, kind, content, and hunk identity. Unified and split views render the same row model.

## Pocket

A pocket belongs to a source, file, anchored line range, and conversation. Anchors retain old/new blob IDs and hunk context so later changes can be detected instead of silently attaching discussion to wrong code.

Pocket states:

- `open` — active discussion.
- `resolved` — reviewer finished discussion.
- `outdated` — anchored code changed.

Conversation messages remain ordered and immutable. Follow-ups append messages.

Current MVP persists pocket conversations in local application storage. Rust-owned SQLite migration remains planned before multi-repository indexing and search.
