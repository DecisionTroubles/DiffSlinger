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

Automatic Codex step capture remains a separate future adapter. App Server can expose thread IDs, turn IDs, file-change items, and turn diff updates. Other step adapters may use CLI event streams or before/after snapshots.

Adapters may enrich provenance but cannot change core diff or pocket models.
