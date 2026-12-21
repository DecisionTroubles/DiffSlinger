import type { Component } from "solid-js";
import { createMemo, createSignal, For, Show } from "solid-js";
import type { Pocket } from "../../domain/pocket";
import { pocketStore } from "../../features/pockets/pocketStore";
import { reviewStore } from "../../features/review/reviewStore";
import { openRepository, selectCommit, selectReviewFile, selectReviewSource, selectStep } from "../../features/review/repositoryController";
import { IconButton } from "../common/IconButton";
import { WorkspaceOverlay } from "../common/WorkspaceOverlay";

export const ThreadExplorer: Component = () => {
  const [query, setQuery] = createSignal("");
  const [currentSourceOnly, setCurrentSourceOnly] = createSignal(true);
  const groups = createMemo(() => {
    const normalized = query().trim().toLowerCase();
    const matching = pocketStore.pockets().filter((pocket) => {
      if (currentSourceOnly() && pocket.sourceId !== reviewStore.source.id) return false;
      const haystack = `${pocket.title} ${pocket.filePath ?? pocket.anchor.fileId} ${pocket.sourceLabel ?? pocket.sourceId}`.toLowerCase();
      return !normalized || haystack.includes(normalized);
    });
    const grouped = new Map<string, typeof matching>();
    for (const pocket of matching) {
      const filePath = pocket.filePath ?? pocket.anchor.fileId;
      grouped.set(filePath, [...(grouped.get(filePath) ?? []), pocket]);
    }
    return Array.from(grouped);
  });

  async function openThread(pocket: Pocket) {
    if (pocket.repositoryPath && pocket.repositoryPath !== reviewStore.repositoryPath()) {
      await openRepository(pocket.repositoryPath);
      if (reviewStore.repositoryPath() !== pocket.repositoryPath) {
        pocketStore.openPocket(pocket.id);
        return;
      }
    }
    if (pocket.sourceId !== reviewStore.source.id) {
      if (pocket.sourceId.startsWith("commit:")) {
        await selectReviewSource("commit");
        await selectCommit(pocket.sourceId.slice("commit:".length));
      } else if (pocket.sourceId.startsWith("working-tree:")) {
        await selectReviewSource("working-tree");
      } else if (pocket.sourceId.startsWith("agent-step:")) {
        await selectStep(pocket.sourceId.slice("agent-step:".length));
      } else if (pocket.sourceId.startsWith("pull-request:")) {
        await selectReviewSource("pull-request");
      }
    }
    if (reviewStore.source.id === pocket.sourceId && reviewStore.selectedFileId() !== pocket.anchor.fileId && reviewStore.files.some((file) => file.id === pocket.anchor.fileId)) {
      await selectReviewFile(pocket.anchor.fileId);
    }
    pocketStore.openPocket(pocket.id);
  }

  return (
    <WorkspaceOverlay label="All review threads" class="thread-explorer" onClose={() => pocketStore.setExplorerOpen(false)}>
        <header class="thread-explorer-header">
          <div><span>REVIEW MEMORY</span><h1>All threads</h1></div>
          <IconButton icon="close" label="Close thread explorer" onClick={() => pocketStore.setExplorerOpen(false)} />
        </header>
        <div class="thread-explorer-tools">
          <input value={query()} onInput={(event) => setQuery(event.currentTarget.value)} placeholder="Search files and conversations…" autofocus />
          <div class="segmented compact">
            <button classList={{ active: currentSourceOnly() }} onClick={() => setCurrentSourceOnly(true)}>Current source</button>
            <button classList={{ active: !currentSourceOnly() }} onClick={() => setCurrentSourceOnly(false)}>All sources</button>
          </div>
        </div>
        <div class="thread-groups">
          <Show when={groups().length > 0} fallback={<div class="empty-explorer"><strong>No matching threads</strong><span>Explain a file or selected lines to create review memory.</span></div>}>
            <For each={groups()}>
              {([filePath, threads]) => (
                <section class="thread-group">
                  <h2>{filePath}</h2>
                  <For each={threads}>
                    {(pocket) => (
                      <button type="button" onClick={() => void openThread(pocket)}>
                        <span class={`status-dot ${pocket.status}`} />
                        <span><strong>{pocket.title}</strong><small>{pocket.sourceLabel ?? pocket.sourceId} · {(pocket.scope ?? "selection") === "file" ? "Whole file" : `Lines ${pocket.anchor.startLine}–${pocket.anchor.endLine}`}</small></span>
                        <span>{pocket.messages.length}</span>
                      </button>
                    )}
                  </For>
                </section>
              )}
            </For>
          </Show>
        </div>
    </WorkspaceOverlay>
  );
};
