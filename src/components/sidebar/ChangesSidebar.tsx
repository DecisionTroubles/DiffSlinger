import type { Component } from "solid-js";
import { createEffect, createMemo, createSignal, For, onCleanup, Show } from "solid-js";
import { chooseRepository, openCommitHistory, selectReviewFile, selectStep } from "../../features/review/repositoryController";
import { reviewStore } from "../../features/review/reviewStore";
import { buildFileGroups, type FileGroupNode } from "../../lib/fileGrouping";
import { FolderIcon, FileIcon } from "../common/EntryIcons";
import { RepositoryMenu } from "./RepositoryMenu";
import { copyText } from "../../lib/clipboard";

export const ChangesSidebar: Component = () => {
  const [copiedCommit, setCopiedCommit] = createSignal(false);
  const [collapsedFolders, setCollapsedFolders] = createSignal(new Set<string>());
  const reviewedCount = () => reviewStore.viewedFiles().size;
  const selectedCommit = () => reviewStore.commits.find((commit) => commit.hash === reviewStore.selectedCommitHash());
  const newestSteps = () => [...reviewStore.steps].reverse();
  const fileButtons = new Map<string, HTMLButtonElement>();
  let scrollFrame: number | undefined;

  const fileGroups = createMemo(() => buildFileGroups(reviewStore.files.map((file) => file.path), reviewStore.files));

  function toggleFolder(path: string) {
    setCollapsedFolders((current) => {
      const next = new Set(current);
      if (next.has(path)) next.delete(path);
      else next.add(path);
      return next;
    });
  }

  createEffect(() => {
    const fileId = reviewStore.selectedFileId();
    if (!fileId) return;
    if (scrollFrame !== undefined) window.cancelAnimationFrame(scrollFrame);
    scrollFrame = window.requestAnimationFrame(() => {
      fileButtons.get(fileId)?.scrollIntoView({ block: "nearest", inline: "nearest" });
      scrollFrame = undefined;
    });
  });

  onCleanup(() => {
    if (scrollFrame !== undefined) window.cancelAnimationFrame(scrollFrame);
    fileButtons.clear();
  });

  const renderGroup = (group: FileGroupNode, depth: number) => {
    const collapsed = () => collapsedFolders().has(group.path);
    return (
      <Show
        when={group.children.length > 0}
        fallback={
          <For each={group.files}>
            {(file) => (
              <button
                ref={(element) => fileButtons.set(file.id, element)}
                type="button"
                tabIndex={-1}
                class="file-item"
                style={{ "--depth": `${depth}` }}
                classList={{ active: reviewStore.selectedFileId() === file.id }}
                onClick={() => void selectReviewFile(file.id)}
              >
                <span class="review-dot" classList={{ viewed: reviewStore.viewedFiles().has(file.id) }} aria-label={reviewStore.viewedFiles().has(file.id) ? "Viewed" : "Not viewed"}>
                  {reviewStore.viewedFiles().has(file.id) ? "✓" : ""}
                </span>
                <FileIcon class={`status-${file.status}`} />
                <span class="file-path">{file.path}</span>
                <span class="file-stats"><span class="addition">+{file.additions}</span><span class="deletion">−{file.deletions}</span></span>
              </button>
            )}
          </For>
        }
      >
        <div class="folder-group">
          <button
            type="button"
            tabIndex={-1}
            class="folder-item"
            style={{ "--depth": `${depth}` }}
            aria-expanded={!collapsed()}
            onClick={() => toggleFolder(group.path)}
          >
            <span class="folder-caret" classList={{ collapsed: collapsed() }}>▸</span>
            <FolderIcon />
            <span class="folder-name">{group.name}</span>
            <span class="file-stats"><span class="addition">+{group.stats.additions}</span><span class="deletion">−{group.stats.deletions}</span></span>
          </button>
          <Show when={!collapsed()}>
            <For each={group.children}>{(child) => renderGroup(child, depth + 1)}</For>
            <For each={group.files}>
              {(file) => (
                <button
                  ref={(element) => fileButtons.set(file.id, element)}
                  type="button"
                  tabIndex={-1}
                  class="file-item"
                  style={{ "--depth": `${depth + 1}` }}
                  classList={{ active: reviewStore.selectedFileId() === file.id }}
                  onClick={() => void selectReviewFile(file.id)}
                >
                  <span class="review-dot" classList={{ viewed: reviewStore.viewedFiles().has(file.id) }} aria-label={reviewStore.viewedFiles().has(file.id) ? "Viewed" : "Not viewed"}>
                    {reviewStore.viewedFiles().has(file.id) ? "✓" : ""}
                  </span>
                  <FileIcon class={`status-${file.status}`} />
                  <span class="file-path">{file.path}</span>
                  <span class="file-stats"><span class="addition">+{file.additions}</span><span class="deletion">−{file.deletions}</span></span>
                </button>
              )}
            </For>
          </Show>
        </div>
      </Show>
    );
  };

  async function copyCommit() {
    const commit = selectedCommit();
    if (!commit) return;
    try {
      await copyText(commit.hash);
      setCopiedCommit(true);
      window.setTimeout(() => setCopiedCommit(false), 1200);
    } catch {
      reviewStore.setError("Could not copy commit hash.");
    }
  }

  return (
    <aside class="changes-sidebar" aria-label="Changed files">
      <div class="sidebar-heading">
        <RepositoryMenu />
        <button type="button" class="project-add" title="Open repository (Ctrl+O)" aria-label="Open repository" onClick={() => void chooseRepository()}>+</button>
      </div>

      <div class="source-summary">
        <section class="source-strip">
          <strong>{reviewStore.source.label}</strong>
          <Show
            when={reviewStore.sourceKind() === "commit" && selectedCommit()}
            fallback={<p>{reviewStore.source.description}</p>}
          >
            {(commit) => (
              <div class="commit-message">
                <p class="commit-subject">{commit().subject}</p>
                <span class="commit-meta">{commit().author} · {commit().authoredDate}</span>
                <Show when={commit().body}>
                  <details class="commit-body">
                    <summary>Commit body</summary>
                    <p>{commit().body}</p>
                  </details>
                </Show>
              </div>
            )}
          </Show>
          <div class="source-stats">
            <span>{reviewStore.source.filesChanged} files</span>
            <span class="addition">+{reviewStore.source.additions}</span>
            <span class="deletion">−{reviewStore.source.deletions}</span>
          </div>
        </section>
        <Show when={reviewStore.sourceKind() === "commit" && reviewStore.commits.length > 0}>
          <div class="commit-picker" role="group" aria-label="Commit actions">
            <button type="button" class="commit-copy" title="Copy full commit hash" onClick={() => void copyCommit()}>{copiedCommit() ? "Copied" : selectedCommit()?.hash.slice(0, 7)}</button>
            <button type="button" class="commit-history-trigger" title="Open Git history (Shift+C)" onClick={() => void openCommitHistory()}>
              <span>Browse history</span>
              <small>{reviewStore.gitWorkspace()?.currentBranch || "Detached HEAD"} · {reviewStore.commits.length} commits</small>
            </button>
          </div>
        </Show>
        <Show when={reviewStore.files.length > 0}>
          <button type="button" class="change-map-trigger" title="Open change map (Shift+M)" onClick={() => reviewStore.setMapOpen(true)}>
            <span>Change map</span>
            <small>{reviewStore.source.filesChanged} files across project</small>
          </button>
        </Show>
        <Show when={reviewStore.sourceKind() === "agent-step" && reviewStore.steps.length > 0}>
          <div class="step-picker">
            <span>STEP</span>
            <select value={reviewStore.selectedStepId()} onChange={(event) => void selectStep(event.currentTarget.value)}>
              <For each={newestSteps()}>
                {(step) => <option value={step.id}>Step {step.sequence} · {new Date(step.createdAt).toLocaleTimeString()}</option>}
              </For>
            </select>
          </div>
        </Show>
        <Show when={reviewStore.error()}>{(error) => <div class="repository-error">{error()}</div>}</Show>
      </div>

      <nav class="file-list">
        <For each={fileGroups()}>{(group) => renderGroup(group, 0)}</For>
      </nav>

      <div class="review-progress">
        <span>{reviewedCount()} of {reviewStore.files.length} reviewed</span>
        <div class="progress-track"><span style={{ width: `${reviewStore.files.length ? (reviewedCount() / reviewStore.files.length) * 100 : 0}%` }} /></div>
      </div>
    </aside>
  );
};
