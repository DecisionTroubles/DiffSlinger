# Agent integrations

Provider adapters normalize external events into:

```text
thread started
turn started
file changed
turn diff updated
turn completed / interrupted / failed
```

Codex explanations currently use non-interactive `codex exec` with repository-scoped, read-only access. The selected lines, bounded diff context, source identity, and recent pocket conversation are sent through stdin; the final response is read from stdout.

Provider-neutral step capture is implemented with before/after Git checkpoints around stable filesystem edit bursts. It works with Codex, Claude, Cursor, manual edits, and other tools, but labels edit batches rather than claiming exact AI turn provenance.

Exact Codex turn capture remains a future App Server adapter. A provider-owned session can expose thread IDs, turn IDs, file-change items, and turn boundaries, then replace inferred timing with authoritative provenance. This matches the checkpoint-before/checkpoint-after approach used by [T3 Code](https://github.com/pingdotgg/t3code/blob/main/apps/server/src/orchestration/Layers/CheckpointReactor.ts).

Adapters may enrich provenance but cannot change core diff or pocket models.
