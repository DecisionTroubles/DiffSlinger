import type { Component, ParentComponent } from "solid-js";
import { createEffect, lazy, onMount, Show } from "solid-js";
import { HashRouter, Route, useLocation } from "@solidjs/router";
import { AppHeader } from "../components/shell/AppHeader";
import { ReviewPage } from "../pages/ReviewPage";
import { SettingsPage } from "../pages/SettingsPage";
import { GlobalShortcuts } from "./GlobalShortcuts";
import { settingsStore } from "../features/settings/settingsStore";
import { reviewStore } from "../features/review/reviewStore";
import { repositoryHistoryStore } from "../features/repositories/repositoryHistoryStore";
import { openRepository } from "../features/review/repositoryController";
import { ProviderSetup } from "../components/settings/ProviderSetup";
import { trackRepository } from "../features/review/liveReviewController";

const UnderstandPage = lazy(() => import("../pages/UnderstandPage"));

const Shell: ParentComponent = (props) => {
  const location = useLocation();
  return (
    <div class="app-shell" style={{ "--font-size": `${settingsStore.settings().fontSize}px` }}>
      <GlobalShortcuts />
      <AppHeader />
      {props.children}
      <Show when={location.pathname !== "/understand" && settingsStore.settings().aiProvider === null}>
        <ProviderSetup />
      </Show>
    </div>
  );
};

export const App: Component = () => {
  createEffect(() => reviewStore.setDiffMode(settingsStore.settings().defaultDiffMode));
  createEffect(() => {
    const repositoryPath = reviewStore.repositoryPath();
    if (repositoryPath) {
      void trackRepository(repositoryPath).catch((error) => {
        reviewStore.setError(error instanceof Error ? error.message : String(error));
      });
    }
  });
  onMount(() => {
    const recent = repositoryHistoryStore.repositories()[0];
    if (recent && "__TAURI_INTERNALS__" in window) void openRepository(recent.path);
  });
  return (
    <HashRouter root={Shell}>
      <Route path="/" component={ReviewPage} />
      <Route path="/understand" component={UnderstandPage} />
      <Route path="/settings" component={SettingsPage} />
    </HashRouter>
  );
};
