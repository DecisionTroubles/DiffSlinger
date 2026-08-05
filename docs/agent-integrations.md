# Agent integrations

Provider adapters normalize external events into:

```text
thread started
turn started
file changed
turn diff updated
turn completed / interrupted / failed
```

Codex is first target because App Server exposes thread IDs, turn IDs, file-change items, and turn diff updates. Other adapters may use CLI event streams or before/after snapshots.

Adapters may enrich provenance but cannot change core diff or pocket models.

