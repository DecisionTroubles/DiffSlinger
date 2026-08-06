import type { Component } from "solid-js";
import { createMemo, For, Show } from "solid-js";
import { pocketStore } from "../../features/pockets/pocketStore";
import { reviewStore } from "../../features/review/reviewStore";
import { IconButton } from "../common/IconButton";

export const ThreadRail: Component = () => {
  const threads = createMemo(() => pocketStore.pockets().filter((pocket) =>
    pocket.sourceId === reviewStore.source.id && pocket.anchor.fileId === reviewStore.selectedFileId(),
  ));

  return (
    <aside class="thread-rail" aria-label="Current file threads">
      <header class="thread-rail-header">
        <div><strong>Threads</strong><span>{threads().length}</span></div>
        <IconButton icon="close" label="Close file threads" onClick={() => pocketStore.setPanelOpen(false)} />
      </header>
      <button type="button" class="all-threads-button" onClick={pocketStore.openExplorer}>
        <span>All threads</span><span>{pocketStore.pockets().length}</span>
      </button>
      <div class="thread-list">
        <Show when={threads().length > 0} fallback={<div class="empty-threads"><span>No threads for this file</span><small>Select lines or press E for file explanation.</small></div>}>
          <For each={threads()}>
            {(pocket) => (
              <button type="button" class="thread-item" onClick={() => pocketStore.openPocket(pocket.id)}>
                <span class={`status-dot ${pocket.status}`} />
                <span>
                  <strong>{pocket.title}</strong>
                  <small>{(pocket.scope ?? "selection") === "file" ? "Whole file diff" : `Lines ${pocket.anchor.startLine}–${pocket.anchor.endLine}`} · {pocket.messages.length}</small>
                </span>
              </button>
            )}
          </For>
        </Show>
      </div>
    </aside>
  );
};
