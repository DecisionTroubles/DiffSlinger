# Performance contract

## Budgets

| Interaction | Budget |
| --- | ---: |
| Warm first paint | 150 ms |
| Cold first paint | 400 ms |
| Cached file switch | 30 ms |
| Uncached file switch | 120 ms |
| Pocket open | 16 ms |
| Local search response | 50 ms |
| Scrolling | 60 FPS minimum |

Budgets are targets until measured on packaged builds.

## Hot-path rules

- Never wait for AI to update review UI.
- Never compute every file diff before showing filenames.
- Never mount every line in a large diff.
- Cache by old blob, new blob, and diff options.
- Invalidate touched files, not whole repositories.
- Show plain code before optional syntax highlighting finishes.
- Run Shiki off the UI thread, retain one highlighter, and lazy-load only the selected grammar.
- Cache the latest 20 content/language token sets; binary, unsupported, and over-1-MB files remain plain.
- Prefetch only adjacent files and stop under memory pressure.

## Required benchmark fixtures

- 1,000 changed files.
- 100,000 changed lines.
- Large single-line files.
- Binary files and renames.
- 1,000 saved pockets.
- Working-tree changes arriving during review.
