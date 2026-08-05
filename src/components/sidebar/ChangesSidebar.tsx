import type { Component } from "solid-js";
import { For, Show } from "solid-js";
import { selectCommit, selectReviewFile } from "../../features/review/repositoryController";
import { reviewStore } from "../../features/review/reviewStore";
import { RepositoryMenu } from "./RepositoryMenu";

export const ChangesSidebar: Component = () => {
  const reviewedCount = () => reviewStore.viewedFiles().size;

  return (
    <aside class="changes-sidebar" aria-label="Changed files">
      <div class="sidebar-heading">
        <RepositoryMenu />
        <span class="change-count">{reviewStore.files.length}</span>
      </div>

      <div class="source-summary">
        <section class="source-strip">
          <strong>{reviewStore.source.label}</strong>
          <p>{reviewStore.source.description}</p>
          <div class="source-stats">
            <span>{reviewStore.source.filesChanged} files</span>
            <span class="addition">+{reviewStore.source.additions}</span>
            <span class="deletion">−{reviewStore.source.deletions}</span>
          </div>
        </section>
        <Show when={reviewStore.sourceKind() === "commit" && reviewStore.commits.length > 0}>
          <label class="commit-picker">
            <span>Commit</span>
            <select value={reviewStore.selectedCommitHash()} onChange={(event) => void selectCommit(event.currentTarget.value)}>
              <For each={reviewStore.commits}>
                {(commit) => <option value={commit.hash}>{commit.shortHash} · {commit.subject}</option>}
              </For>
            </select>
          </label>
        </Show>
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
              <span class="file-path">{file.path}</span>
              <span class="file-stats"><span class="addition">+{file.additions}</span><span class="deletion">−{file.deletions}</span></span>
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
