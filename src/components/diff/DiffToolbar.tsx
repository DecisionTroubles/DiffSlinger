import type { Component } from "solid-js";
import { createSignal, Show } from "solid-js";
import { reviewStore } from "../../features/review/reviewStore";
import { openInNeovim } from "../../services/desktop";
import { settingsStore } from "../../features/settings/settingsStore";
import { moveReviewFile } from "../../features/review/repositoryController";
import { syntaxStore } from "../../features/syntax/syntaxStore";
import { IconButton } from "../common/IconButton";
import { copyText } from "../../lib/clipboard";

export const DiffToolbar: Component = () => {
  const [copiedCommit, setCopiedCommit] = createSignal(false);
  const file = () => reviewStore.selectedFile();

  async function copyCurrentCommit() {
    const hash = reviewStore.selectedCommitHash();
    if (!hash) return;
    try {
      await copyText(hash);
      setCopiedCommit(true);
      window.setTimeout(() => setCopiedCommit(false), 1200);
    } catch {
      reviewStore.setError("Could not copy commit hash.");
    }
  }

  async function openSelectedInNeovim() {
    try {
      await openInNeovim(reviewStore.repositoryPath() ?? ".", file().path, 1, settingsStore.settings().neovimCommand, settingsStore.settings().neovimServerAddress);
    } catch (error) {
      reviewStore.setError(error instanceof Error ? error.message : String(error));
    }
  }

  return (
    <header class="diff-header">
      <div class="diff-toolbar">
        <div class="file-heading">
          <Show when={reviewStore.sourceKind() === "commit"} fallback={<span class="muted">{reviewStore.source.label.split(" · ")[0]}</span>}>
            <button type="button" class="commit-breadcrumb" title="Copy full commit hash" onClick={() => void copyCurrentCommit()}>{copiedCommit() ? "Copied" : reviewStore.selectedCommitHash().slice(0, 7)}</button>
          </Show>
          <span class="path-divider">/</span>
          <strong>{file().path}</strong>
          <span class="addition">+{file().additions}</span>
          <span class="deletion">−{file().deletions}</span>
          <Show when={syntaxStore.loading()}><span class="syntax-status">Highlighting…</span></Show>
        </div>

        <div class="toolbar-actions">
          <button type="button" class="explain-button" onClick={() => window.dispatchEvent(new Event("diffslinger:explain-selection"))}>Explain</button>
          <div class="segmented compact" aria-label="Diff layout">
            <button classList={{ active: reviewStore.diffMode() === "unified" }} onClick={() => reviewStore.setDiffMode("unified")}>Unified</button>
            <button classList={{ active: reviewStore.diffMode() === "split" }} onClick={() => reviewStore.setDiffMode("split")}>Split</button>
          </div>
          <IconButton icon="chevron-left" label="Previous file" onClick={() => void moveReviewFile(-1)} />
          <IconButton icon="chevron-right" label="Next file" onClick={() => void moveReviewFile(1)} />
          <button type="button" class="viewed-button" classList={{ active: reviewStore.viewedFiles().has(file().id) }} onClick={() => reviewStore.toggleViewed()}>
            {reviewStore.viewedFiles().has(file().id) ? "✓ Viewed" : "Mark viewed"}
          </button>
          <IconButton icon="nvim" label="Open in connected Neovim" onClick={() => void openSelectedInNeovim()} />
        </div>
      </div>
      <Show when={file().status !== "modified"}>
        <div class={`file-lifecycle-bar ${file().status}`} role="status" aria-label={file().status === "added" ? "New file" : "Deleted file"}>
          <strong>{file().status === "added" ? "New file" : "Deleted"}</strong>
          <span>{file().status === "added" ? `${file().additions} lines added` : `${file().deletions} lines removed`}</span>
        </div>
      </Show>
    </header>
  );
};
