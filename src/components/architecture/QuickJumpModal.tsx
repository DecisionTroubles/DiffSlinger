import type { Component } from "solid-js";
import { createEffect, createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import * as api from "../../features/explore/exploreApi";
import {
  architectureStore,
  zoomToModule,
  zoomToSymbol,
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
    }, 80);
    onCleanup(() => window.clearTimeout(timer));
  });

  const matchingModules = createMemo(() => {
    const q = query().trim().toLowerCase();
    const mods = architectureStore.blueprint()?.modules ?? [];
    if (!q) return mods.slice(0, 6);
    return mods
      .filter(
        (m) =>
          m.label.toLowerCase().includes(q) ||
          m.path.toLowerCase().includes(q) ||
          m.layer.toLowerCase().includes(q),
      )
      .slice(0, 5);
  });

  function close() {
    architectureStore.setQuickJumpOpen(false);
  }

  async function pickHit(hit: SearchHit) {
    close();
    await zoomToSymbol(hit.symbolId);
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
      } else if (matchingModules()[0]) {
        event.preventDefault();
        const mod = matchingModules()[0];
        close();
        void zoomToModule(mod.path);
      }
    }
  }

  return (
    <div class="jump-backdrop" onClick={close}>
      <div
        class="jump-modal"
        role="dialog"
        aria-label="Jump to module or symbol"
        onClick={(e) => e.stopPropagation()}
        onKeyDown={onKeyDown}
      >
        <input
          ref={inputRef}
          type="search"
          class="jump-input"
          value={query()}
          onInput={(e) => setQuery(e.currentTarget.value)}
          placeholder="Jump to any module, function, type, or command…"
        />

        <div class="jump-results">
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
                    <span class="jump-kind">{hit.kind}</span>
                    <strong>{hit.qualifiedName}</strong>
                  </span>
                  <small>
                    {hit.relPath}:{hit.startLine}
                  </small>
                </button>
              )}
            </For>
          </Show>

          <Show when={matchingModules().length > 0}>
            <div class="jump-group-label">Modules</div>
            <For each={matchingModules()}>
              {(mod) => (
                <button
                  type="button"
                  class="jump-row"
                  onClick={() => {
                    close();
                    void zoomToModule(mod.path);
                  }}
                >
                  <span class="jump-main">
                    <span class="jump-kind">{mod.layer}</span>
                    <strong>{mod.label}</strong>
                  </span>
                  <small>
                    {mod.fileCount} files · {mod.symbolCount} symbols
                  </small>
                </button>
              )}
            </For>
          </Show>

          <Show
            when={
              query().trim().length > 0 &&
              hits().length === 0 &&
              matchingModules().length === 0
            }
          >
            <div class="arch-muted">No matching modules or symbols.</div>
          </Show>
        </div>
      </div>
    </div>
  );
};
