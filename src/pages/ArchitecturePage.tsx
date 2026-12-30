import type { Component } from "solid-js";
import { createEffect, For, onCleanup, onMount, Show } from "solid-js";
import { FlowOverview } from "../components/architecture/FlowOverview";
import { FlowWorkspace } from "../components/architecture/FlowWorkspace";
import { QuickJumpModal } from "../components/architecture/QuickJumpModal";
import * as api from "../features/explore/exploreApi";
import {
  architectureStore,
  backToOverview,
  openProjectInArchitecture,
} from "../features/explore/architectureStore";
import { projectStore } from "../features/project/projectStore";
import { repositoryHistoryStore } from "../features/repositories/repositoryHistoryStore";

export const ArchitecturePage: Component = () => {
  createEffect(() => {
    const activePath = projectStore.projectPath();
    const indexed = architectureStore.project();
    if (!activePath || !api.isDesktopRuntime() || architectureStore.indexing()) return;
    const norm = (value: string) =>
      value.replace(/\\/g, "/").replace(/^\/\/\?\//, "").replace(/\/+$/, "").toLowerCase();
    if (!indexed || norm(indexed.rootPath) !== norm(activePath)) {
      void openProjectInArchitecture(activePath);
    }
  });

  onMount(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        architectureStore.setQuickJumpOpen((open) => !open);
        return;
      }
      if (event.key === "Escape") {
        if (architectureStore.quickJumpOpen()) {
          architectureStore.setQuickJumpOpen(false);
        } else if (architectureStore.focusedSymbolId() !== null) {
          backToOverview();
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    onCleanup(() => window.removeEventListener("keydown", onKeyDown));
  });

  async function pickFolder() {
    const picked = await api.pickProjectFolder();
    if (picked) await openProjectInArchitecture(picked);
  }

  return (
    <main class="arch-page">
      <Show when={architectureStore.error()}>
        {(msg) => <div class="arch-error-banner" role="alert">{msg()}</div>}
      </Show>

      <Show
        when={api.isDesktopRuntime()}
        fallback={
          <div class="arch-empty">
            <strong>Desktop runtime required</strong>
            <p>Launch DiffSlinger as a desktop app to analyze local codebases.</p>
          </div>
        }
      >
        <Show
          when={architectureStore.project()}
          fallback={
            <div class="arch-empty">
              <h1>{architectureStore.indexing() ? "Analyzing architecture…" : "Break down any codebase"}</h1>
              <p>
                Open a repository or folder to auto-discover its end-to-end execution flows,
                IPC boundaries, nested function logic, and synchronized code.
              </p>
              <button type="button" class="arch-primary-btn" onClick={() => void pickFolder()}>
                Open project folder
              </button>
              <Show when={repositoryHistoryStore.repositories().length > 0}>
                <div class="arch-recent">
                  <span>Recent projects</span>
                  <div class="arch-recent-list">
                    <For each={repositoryHistoryStore.repositories().slice(0, 5)}>
                      {(repo) => (
                        <button
                          type="button"
                          class="arch-btn"
                          onClick={() => void openProjectInArchitecture(repo.path)}
                        >
                          {repo.name}
                        </button>
                      )}
                    </For>
                  </div>
                </div>
              </Show>
            </div>
          }
        >
          <Show when={architectureStore.focusedSymbolId() !== null} fallback={<FlowOverview />}>
            <FlowWorkspace />
          </Show>
        </Show>
      </Show>

      <Show when={architectureStore.quickJumpOpen()}>
        <QuickJumpModal />
      </Show>
    </main>
  );
};
