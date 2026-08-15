# Product behavior

## Review

- Sidebar toggles without losing selected file.
- Source selector supports agent step, commit, pull request, and working tree.
- `Ctrl+Tab` cycles source kinds; `Ctrl+Shift+Tab` cycles in reverse.
- Commit controls show a seven-character hash and copy the complete hash when activated.
- Project opening is available through a direct add button and `Ctrl+O`.
- Project switcher shows saved-project count before opening, then lists up to 12 recent repositories with paths, current-project state, removal controls, and an explicit empty state.
- Diff switches between unified and split views.
- Diffs show complete files by default and use character-level emphasis inside changed text while unchanged code remains neutral; the previous filled-line emphasis remains optional.
- Whole-file additions and deletions use neutral code rendering with a lifecycle badge in the toolbar; unified mode collapses the line-number column that cannot contain content.
- Added/deleted lifecycle appears in a dedicated full-width status bar. Opening a new file starts at its top; opening a modified or deleted file centers its first changed line and resets horizontal scroll.
- Neovim action is an icon button with accessible label and a configurable executable. Arguments are passed directly; no shell command string is evaluated.
- Files and hunks support viewed state and keyboard navigation; `J`/`K` keep the selected file visible while moving.
- `Shift+C` opens searchable Git history from any source in an open repository.
- Working-tree files refresh automatically while the repository changes without resetting current selection or reviewed state.
- Steps capture stable edit bursts after a short quiet window and expose each batch as a selectable diff.
- Changes sidebar width is pointer-draggable, keyboard-adjustable, double-click resettable, and persisted locally.
- Settings exposes a persisted 12–20px font size that updates navigation, sidebar, diffs, and AI responses immediately.
- Commit subjects wrap within sidebar width; author/date stay separate, and optional commit bodies remain collapsed until requested.

## AI review

1. Reviewer presses `E` or Explain with no selection to explain the current file diff.
2. Reviewer highlights changed lines and presses `E` to explain only that block.
3. Explanation opens in a 90% review workspace with conversation and raw-context views.
4. Codex responses render as sanitized Markdown with headings, lists, tables, inline code, and code blocks.
5. Current-file thread rail contains only conversations for the active source and file.
6. Separate searchable thread explorer provides current-source and all-source history; new threads retain repository/source metadata for navigation restoration.
7. Follow-ups and quick actions reuse bounded context through the read-only Codex provider.

## Settings

Dedicated settings route owns appearance, diff behavior, integrations, hotkeys, AI provider, Codex executable/model, and context limits. First launch asks whether to use Codex or continue without AI.
