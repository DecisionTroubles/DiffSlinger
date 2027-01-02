import type { Component } from "solid-js";
import { A, useLocation, useNavigate } from "@solidjs/router";
import { For, Show } from "solid-js";
import * as api from "../../features/explore/exploreApi";
import { architectureStore, openProjectInArchitecture } from "../../features/explore/architectureStore";
import { pocketStore } from "../../features/pockets/pocketStore";
import { projectStore } from "../../features/project/projectStore";
import { repositoryHistoryStore } from "../../features/repositories/repositoryHistoryStore";
import { openRepository } from "../../features/review/repositoryController";
import { reviewStore } from "../../features/review/reviewStore";
import { updaterStore } from "../../features/updater/updaterStore";
import { Icon } from "../common/Icon";
import { IconButton } from "../common/IconButton";

export const AppHeader: Component = () => {
  const location = useLocation();
  const navigate = useNavigate();
  let menuRef: HTMLDetailsElement | undefined;

  const isDiff = () => location.pathname === "/diff";
  const isPatterns = () => location.pathname === "/patterns" || location.pathname === "/understand";
  const activeName = () =>
    architectureStore.project()?.name ?? (projectStore.projectName() || "Open project");

  async function selectProject(path: string) {
    if (menuRef) menuRef.open = false;
    projectStore.setProjectPath(path);
    void openProjectInArchitecture(path);
    void openRepository(path);
  }

  async function browseProject() {
    if (menuRef) menuRef.open = false;
    const picked = await api.pickProjectFolder();
    if (picked) await selectProject(picked);
  }

  return (
    <header class="app-header">
      <div class="brand-area">
        <Show when={isDiff()}>
          <IconButton
            icon="sidebar"
            label="Toggle changes sidebar"
            active={reviewStore.sidebarOpen()}
            onClick={() => reviewStore.setSidebarOpen((open) => !open)}
          />
        </Show>
        <A class="brand" href="/">Scope</A>

        <details class="header-project-menu" ref={menuRef}>
          <summary title={projectStore.projectPath() ?? "Choose project folder"}>
            <span
              class="header-sync-dot"
              classList={{
                busy: architectureStore.indexing() || architectureStore.syncing(),
                ready: Boolean(architectureStore.project()),
              }}
            />
            <span class="header-project-name">{activeName()}</span>
            <Icon name="chevron-down" size={12} />
          </summary>
          <div class="header-project-popover">
            <button type="button" class="header-project-open" onClick={() => void browseProject()}>
              <Icon name="plus" size={13} /> Open folder or repo…
            </button>
            <Show when={repositoryHistoryStore.repositories().length > 0}>
              <div class="header-project-label">Recent</div>
              <For each={repositoryHistoryStore.repositories().slice(0, 8)}>
                {(repo) => (
                  <button
                    type="button"
                    class="header-project-item"
                    classList={{
                      active: repo.path.toLowerCase() === projectStore.projectPath()?.toLowerCase(),
                    }}
                    onClick={() => void selectProject(repo.path)}
                  >
                    <strong>{repo.name}</strong>
                    <small>{repo.path}</small>
                  </button>
                )}
              </For>
            </Show>
          </div>
        </details>
      </div>

      <nav class="source-tabs" aria-label="Primary workspace">
        <A class="nav-tab" classList={{ active: location.pathname === "/" }} href="/">Architecture</A>
        <A class="nav-tab" classList={{ active: isPatterns() }} href="/patterns">Patterns</A>
        <A class="nav-tab" classList={{ active: isDiff() }} href="/diff">Diff</A>
      </nav>

      <div class="header-actions">
        <Show when={architectureStore.project()}>
          <button
            type="button"
            class="header-jump-btn"
            title="Search any symbol or flow (Ctrl+K)"
            onClick={() => {
              if (location.pathname !== "/") navigate("/");
              architectureStore.setQuickJumpOpen(true);
            }}
          >
            <span>Jump</span>
            <kbd>Ctrl+K</kbd>
          </button>
        </Show>
        <Show when={isDiff()}>
          <IconButton
            icon="pockets"
            label="Toggle file threads"
            active={pocketStore.panelOpen()}
            onClick={() => pocketStore.setPanelOpen((open) => !open)}
          />
        </Show>
        <A
          class="icon-link"
          classList={{ "has-update": Boolean(updaterStore.availableUpdate()) }}
          href={location.pathname === "/settings" ? "/" : "/settings"}
          title={
            location.pathname === "/settings"
              ? "Done"
              : updaterStore.availableUpdate()
                ? `Settings (Update v${updaterStore.availableUpdate()!.version} available)`
                : "Settings"
          }
          aria-label={location.pathname === "/settings" ? "Done" : "Settings"}
        >
          {location.pathname === "/settings" ? "Done" : <span aria-hidden="true">⚙</span>}
        </A>
      </div>
    </header>
  );
};
