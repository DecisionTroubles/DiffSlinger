import type { Component } from "solid-js";
import { A, useLocation } from "@solidjs/router";
import { createSignal, For, lazy, Show } from "solid-js";
import { sourceTabs } from "../../domain/reviewSources";
import { reviewStore } from "../../features/review/reviewStore";
import { pocketStore } from "../../features/pockets/pocketStore";
import { IconButton } from "../common/IconButton";
import { selectReviewSource } from "../../features/review/repositoryController";

const WalkthroughWorkspace = lazy(() => import("../walkthroughs/WalkthroughWorkspace"));

export const AppHeader: Component = () => {
  const location = useLocation();
  const [walkthroughOpen, setWalkthroughOpen] = createSignal(false);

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

      <Show when={location.pathname === "/"} fallback={<div class="route-title">{location.pathname === "/settings" ? "Settings" : "Understand"}</div>}>
        <nav class="source-tabs" aria-label="Review source">
          <For each={sourceTabs}>
            {(tab) => (
              <button
                type="button"
                classList={{ active: reviewStore.sourceKind() === tab.kind }}
                onClick={() => void selectReviewSource(tab.kind)}
              >
                {tab.label}
              </button>
            )}
          </For>
        </nav>
      </Show>

      <div class="header-actions">
        <Show when={location.pathname !== "/settings"}>
          <A class="icon-link" href={location.pathname === "/understand" ? "/" : "/understand"}>
            {location.pathname === "/understand" ? "Review" : "Understand"}
          </A>
        </Show>
        <Show when={location.pathname === "/"}>
          <button class="walkthrough-launch" type="button" aria-haspopup="dialog" onClick={() => setWalkthroughOpen(true)}>
            Walkthroughs
          </button>
          <Show when={walkthroughOpen()}>
            <WalkthroughWorkspace onClose={() => setWalkthroughOpen(false)} />
          </Show>
          <IconButton
            icon="pockets"
            label="Toggle file threads"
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
