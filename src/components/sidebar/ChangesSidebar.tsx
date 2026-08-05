import type { Component } from "solid-js";
import { For, Show } from "solid-js";
import { reviewStore } from "../../features/review/reviewStore";
import { chooseRepository, selectReviewFile } from "../../features/review/repositoryController";

export const ChangesSidebar: Component = () => {
  const reviewedCount = () => reviewStore.viewedFiles().size;

  return (
    <aside class="changes-sidebar" aria-label="Changed files">
      <div class="sidebar-heading">
        <span>Changes <span class="muted">{reviewStore.files.length}</span></span>
        <button type="button" class="open-repository" disabled={reviewStore.loading()} onClick={() => void chooseRepository()}>
          {reviewStore.loading() ? "Loading…" : "Open"}
        </button>
      </div>

      <div class="source-summary">
        <section class="source-card">
          <strong>{reviewStore.source.label}</strong>
          <p>{reviewStore.source.description}</p>
          <div class="source-stats">
            <span>{reviewStore.source.filesChanged} files</span>
            <span class="addition">+{reviewStore.source.additions}</span>
            <span class="deletion">−{reviewStore.source.deletions}</span>
          </div>
        </section>
        <Show when={reviewStore.error()}>{(error) => <div class="repository-error">{error()}</div>}</Show>
      </div>

      <nav class="file-list">
        <For each={reviewStore.files}>
          {(file) => (
            <button
              type="button"
              class="file-item"
              classList={{ active: reviewStore.selectedFileId() === file.id }}
              onClick={() => void selectReviewFile(file.id)}
            >
              <span class="review-dot" classList={{ viewed: reviewStore.viewedFiles().has(file.id) }} aria-label={reviewStore.viewedFiles().has(file.id) ? "Viewed" : "Not viewed"}>
                {reviewStore.viewedFiles().has(file.id) ? "✓" : ""}
              </span>
              <span class="file-details">
                <span class="file-path">{file.path}</span>
                <span class="file-stats"><span class="addition">+{file.additions}</span><span class="deletion">−{file.deletions}</span></span>
              </span>
            </button>
          )}
        </For>
      </nav>

      <div class="review-progress">
        <span>{reviewedCount()} of {reviewStore.files.length} reviewed</span>
        <div class="progress-track"><span style={{ width: `${reviewStore.files.length ? (reviewedCount() / reviewStore.files.length) * 100 : 0}%` }} /></div>
      </div>
    </aside>
  );
};
