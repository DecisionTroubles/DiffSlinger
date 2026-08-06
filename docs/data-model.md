# Data model

## Review source

`agent-step`, `commit`, `pull-request`, and `working-tree` all resolve to a before/after snapshot pair. UI behavior remains source-independent.

## Diff

A file diff contains metadata plus ordered rows. Each row has old/new line numbers, kind, content, and hunk identity. Unified and split views render the same row model.

## Review thread

Internal pocket records back user-visible review threads. A thread belongs to a source and file, has `file` or `selection` scope, stores bounded diff context, and owns an ordered conversation. Selection anchors retain row IDs, line range, and hunk identity.

Pocket states:

- `open` — active discussion.
- `resolved` — reviewer finished discussion.
- `outdated` — anchored code changed.

Conversation messages remain ordered and immutable. Follow-ups append messages.

Current MVP persists thread conversations in local application storage. Rust-owned SQLite migration remains planned before large multi-repository indexing.
