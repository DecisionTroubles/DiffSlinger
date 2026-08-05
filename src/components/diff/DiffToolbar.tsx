import type { Component } from "solid-js";
import { reviewStore } from "../../features/review/reviewStore";
import { openInNeovim } from "../../services/desktop";
import { settingsStore } from "../../features/settings/settingsStore";
import { moveReviewFile } from "../../features/review/repositoryController";
import { syntaxStore } from "../../features/syntax/syntaxStore";
import { Show } from "solid-js";
import { IconButton } from "../common/IconButton";

export const DiffToolbar: Component = () => {
  const file = () => reviewStore.selectedFile();

  async function openSelectedInNeovim() {
    try {
      await openInNeovim(reviewStore.repositoryPath() ?? ".", file().path, 1, settingsStore.settings().neovimCommand, settingsStore.settings().neovimServerAddress);
    } catch (error) {
      reviewStore.setError(error instanceof Error ? error.message : String(error));
    }
  }

  return (
    <div class="diff-toolbar">
      <div class="file-heading">
        <span class="muted">{reviewStore.source.label.split(" · ")[0]}</span>
        <span class="path-divider">/</span>
        <strong>{file().path}</strong>
        <span class="addition">+{file().additions}</span>
        <span class="deletion">−{file().deletions}</span>
        <Show when={syntaxStore.loading()}><span class="syntax-status">Highlighting…</span></Show>
      </div>

      <div class="toolbar-actions">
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
  );
};
