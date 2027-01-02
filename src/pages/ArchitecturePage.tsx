import type { Component } from "solid-js";
import { createEffect, For, Match, onCleanup, onMount, Show, Switch } from "solid-js";
import { BlueprintView } from "../components/architecture/BlueprintView";
import { CalmCodeReader } from "../components/architecture/CalmCodeReader";
import { ModuleXRayView } from "../components/architecture/ModuleXRayView";
import { NotesDrawer } from "../components/architecture/NotesDrawer";
import { QuickJumpModal } from "../components/architecture/QuickJumpModal";
import * as api from "../features/explore/exploreApi";
import {
  architectureStore,
  openProjectInArchitecture,
  zoomOutOneLevel,
  zoomToBlueprint,
  zoomToModule,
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
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "j") {
        event.preventDefault();
        architectureStore.setNotesDrawerOpen((open) => !open);
        return;
      }
      if (event.key === "Escape") {
        if (architectureStore.quickJumpOpen()) {
          architectureStore.setQuickJumpOpen(false);
        } else if (architectureStore.notesDrawerOpen()) {
          architectureStore.setNotesDrawerOpen(false);
        } else if (architectureStore.zoomLevel() !== "blueprint") {
          void zoomOutOneLevel();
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

  const activeModuleLabel = () => {
    const path = architectureStore.activeModulePath();
    if (!path) return null;
    return (
      architectureStore.blueprint()?.modules.find((m) => m.path === path)?.label ??
      path.replace(/^src-tauri\/src\//, "").replace(/^src\//, "")
    );
  };

  return (
    <main class="arch-page">
      <Show when={architectureStore.error()}>
        {(msg) => (
          <div class="arch-error-banner" role="alert">
            {msg()}
          </div>
        )}
      </Show>

      <Show
        when={api.isDesktopRuntime()}
        fallback={
          <div class="arch-empty">
            <strong>Desktop runtime required</strong>
            <p>Launch Scope as a desktop app to analyze local codebases.</p>
          </div>
        }
      >
        <Show
          when={architectureStore.project()}
          fallback={
            <div class="arch-empty">
              <h1>
                {architectureStore.indexing()
                  ? "Mapping codebase…"
                  : "Understand any codebase, macro to micro"}
              </h1>
              <p>
                Open any repository or workspace to map its crates and modules, drill into files and method anatomy, and capture navigable notes across the code.
              </p>
              <button
                type="button"
                class="arch-primary-btn"
                onClick={() => void pickFolder()}
              >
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
          <div class="zoom-shell">
            <header class="zoom-bar">
              <nav class="zoom-crumbs" aria-label="Zoom breadcrumb">
                <button
                  type="button"
                  class="zoom-crumb"
                  classList={{ current: architectureStore.zoomLevel() === "blueprint" }}
                  onClick={() => zoomToBlueprint()}
                >
                  {architectureStore.project()?.name}
                </button>

                <For each={architectureStore.moduleHistory()}>
                  {(parentPath) => (
                    <>
                      <span class="zoom-sep">›</span>
                      <button
                        type="button"
                        class="zoom-crumb"
                        onClick={() => void zoomToModule(parentPath, false)}
                      >
                        {parentPath.split("/").at(-1)}
                      </button>
                    </>
                  )}
                </For>

                <Show
                  when={
                    architectureStore.zoomLevel() !== "blueprint" &&
                    architectureStore.activeModulePath()
                  }
                >
                  <span class="zoom-sep">›</span>
                  <button
                    type="button"
                    class="zoom-crumb"
                    classList={{ current: architectureStore.zoomLevel() === "module" }}
                    onClick={() => {
                      const mod = architectureStore.activeModulePath();
                      if (mod) void zoomToModule(mod, false);
                    }}
                  >
                    {activeModuleLabel()}
                  </button>
                </Show>

                <Show
                  when={
                    architectureStore.zoomLevel() === "code" &&
                    architectureStore.activeSymbol()
                  }
                >
                  {(sym) => (
                    <>
                      <span class="zoom-sep">›</span>
                      <span class="zoom-crumb file">
                        {sym().symbol.relPath.split("/").at(-1)}
                      </span>
                      <span class="zoom-sep">›</span>
                      <span class="zoom-crumb current">{sym().symbol.name}</span>
                    </>
                  )}
                </Show>
              </nav>

              <div class="zoom-bar-right">
                <Show when={architectureStore.zoomLevel() !== "blueprint"}>
                  <button
                    type="button"
                    class="zoom-out-btn"
                    title="Zoom out one level (Esc)"
                    onClick={() => void zoomOutOneLevel()}
                  >
                    ← Zoom out
                  </button>
                </Show>
                <button
                  type="button"
                  class="zoom-out-btn"
                  classList={{ active: architectureStore.notesDrawerOpen() }}
                  title="Browse and jump across all code notes (Ctrl+J)"
                  onClick={() => architectureStore.setNotesDrawerOpen((o) => !o)}
                >
                  Notes ({architectureStore.codeNotes().length})
                </button>
                <span class="zoom-level-indicator">
                  {architectureStore.zoomLevel() === "blueprint"
                    ? "1 / 3 · System"
                    : architectureStore.zoomLevel() === "module"
                      ? "2 / 3 · Module"
                      : "3 / 3 · Code"}
                </span>
              </div>
            </header>

            <div class="zoom-stage" classList={{ "with-notes": architectureStore.notesDrawerOpen() }}>
              <div class="zoom-stage-main">
                <Switch>
                  <Match when={architectureStore.zoomLevel() === "blueprint"}>
                    <BlueprintView />
                  </Match>
                  <Match when={architectureStore.zoomLevel() === "module"}>
                    <ModuleXRayView />
                  </Match>
                  <Match when={architectureStore.zoomLevel() === "code"}>
                    <CalmCodeReader />
                  </Match>
                </Switch>
              </div>
              <Show when={architectureStore.notesDrawerOpen()}>
                <NotesDrawer />
              </Show>
            </div>
          </div>
        </Show>
      </Show>

      <Show when={architectureStore.quickJumpOpen()}>
        <QuickJumpModal />
      </Show>
    </main>
  );
};
