import type { Component } from "solid-js";
import { createEffect, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import * as api from "../../features/explore/exploreApi";
import {
  architectureStore,
  openSymbolAsFlow,
  openSystemFlow,
} from "../../features/explore/architectureStore";
import type { SearchHit } from "../../features/explore/exploreTypes";

export const QuickJumpModal: Component = () => {
  let inputRef: HTMLInputElement | undefined;
  const [query, setQuery] = createSignal("");
  const [hits, setHits] = createSignal<SearchHit[]>([]);
  const [activeIndex, setActiveIndex] = createSignal(0);

  onMount(() => {
    inputRef?.focus();
  });

  createEffect(() => {
    const project = architectureStore.project();
    const q = query().trim();
    if (!project || !q) {
      setHits([]);
      setActiveIndex(0);
      return;
    }
    const timer = window.setTimeout(() => {
      void api
        .searchCode(project.id, q, 20)
        .then((rows) => {
          setHits(rows);
          setActiveIndex(0);
        })
        .catch(() => setHits([]));
    }, 90);
    onCleanup(() => window.clearTimeout(timer));
  });

  const matchingFlows = () => {
    const q = query().trim().toLowerCase();
    const all = architectureStore.flows();
    if (!q) return all.slice(0, 6);
    return all.filter((f) => `${f.title} ${f.summary}`.toLowerCase().includes(q)).slice(0, 4);
  };

  function close() {
    architectureStore.setQuickJumpOpen(false);
  }

  async function pickHit(hit: SearchHit) {
    close();
    await openSymbolAsFlow(hit.symbolId);
  }

  function onKeyDown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.preventDefault();
      close();
    } else if (event.key === "ArrowDown") {
      event.preventDefault();
      setActiveIndex((i) => Math.min(Math.max(0, hits().length - 1), i + 1));
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setActiveIndex((i) => Math.max(0, i - 1));
    } else if (event.key === "Enter") {
      const selected = hits()[activeIndex()];
      if (selected) {
        event.preventDefault();
        void pickHit(selected);
      }
    }
  }

  return (
    <div class="jump-backdrop" onClick={close}>
      <div class="jump-modal" role="dialog" aria-label="Jump to symbol or flow" onClick={(e) => e.stopPropagation()} onKeyDown={onKeyDown}>
        <input
          ref={inputRef}
          type="search"
          class="jump-input"
          value={query()}
          onInput={(e) => setQuery(e.currentTarget.value)}
          placeholder="Jump to any function, command, component, or flow…"
        />

        <div class="jump-results">
          <Show when={matchingFlows().length > 0}>
            <div class="jump-group-label">System flows</div>
            <For each={matchingFlows()}>
              {(flow) => (
                <button
                  type="button"
                  class="jump-row"
                  onClick={() => {
                    close();
                    void openSystemFlow(flow);
                  }}
                >
                  <span class="jump-main">
                    <span class="flow-badge ipc">FLOW</span>
                    <strong>{flow.title}</strong>
                  </span>
                  <small>{flow.steps.length} steps</small>
                </button>
              )}
            </For>
          </Show>

          <Show when={hits().length > 0}>
            <div class="jump-group-label">Symbols</div>
            <For each={hits()}>
              {(hit, idx) => (
                <button
                  type="button"
                  class="jump-row"
                  classList={{ active: activeIndex() === idx() }}
                  onClick={() => void pickHit(hit)}
                >
                  <span class="jump-main">
                    <span class={`mini-kind kind-${hit.kind}`}>{hit.kind}</span>
                    <strong>{hit.qualifiedName}</strong>
                  </span>
                  <small>{hit.relPath}:{hit.startLine}</small>
                </button>
              )}
            </For>
          </Show>

          <Show when={query().trim().length > 0 && hits().length === 0 && matchingFlows().length === 0}>
            <div class="arch-muted">No matching symbols or flows.</div>
          </Show>
        </div>
      </div>
    </div>
  );
};
