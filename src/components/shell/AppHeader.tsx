import type { Component } from "solid-js";
import { A, useLocation } from "@solidjs/router";
import { For, Show } from "solid-js";
import { sourceTabs } from "../../domain/reviewSources";
import { reviewStore } from "../../features/review/reviewStore";
import { pocketStore } from "../../features/pockets/pocketStore";
import { IconButton } from "../common/IconButton";

export const AppHeader: Component = () => {
  const location = useLocation();

  return (
    <header class="app-header">
      <div class="brand-area">
        <Show when={location.pathname === "/"}>
          <IconButton
            icon="sidebar"
            label="Toggle changes sidebar"
            active={reviewStore.sidebarOpen()}
            onClick={() => reviewStore.setSidebarOpen((open) => !open)}
          />
        </Show>
        <A class="brand" href="/">DiffSlinger</A>
      </div>

      <Show when={location.pathname === "/"} fallback={<div class="route-title">Settings</div>}>
        <nav class="source-tabs" aria-label="Review source">
          <For each={sourceTabs}>
            {(tab) => (
              <button
                type="button"
                classList={{ active: reviewStore.sourceKind() === tab.kind }}
                disabled={Boolean(reviewStore.repositoryPath()) && tab.kind !== "working-tree"}
                title={Boolean(reviewStore.repositoryPath()) && tab.kind !== "working-tree" ? "Connect a source adapter to use this source" : undefined}
                onClick={() => reviewStore.setSourceKind(tab.kind)}
              >
                {tab.label}
              </button>
            )}
          </For>
        </nav>
      </Show>

      <div class="header-actions">
        <Show when={location.pathname === "/"}>
          <IconButton
            icon="pockets"
            label="Toggle pocket tree"
            active={pocketStore.panelOpen()}
            onClick={() => pocketStore.setPanelOpen((open) => !open)}
          />
        </Show>
        <A class="icon-link" href={location.pathname === "/settings" ? "/" : "/settings"} title={location.pathname === "/settings" ? "Back to review" : "Settings"} aria-label={location.pathname === "/settings" ? "Back to review" : "Settings"}>
          {location.pathname === "/settings" ? "Done" : <span aria-hidden="true">⚙</span>}
        </A>
      </div>
    </header>
  );
};
