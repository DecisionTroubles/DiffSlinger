import type { Component, ParentComponent } from "solid-js";
import { createEffect, lazy, onCleanup, onMount } from "solid-js";
import { HashRouter, Route } from "@solidjs/router";
import { AppHeader } from "../components/shell/AppHeader";
import { UpdateBanner } from "../components/shell/UpdateBanner";
import { ArchitecturePage } from "../pages/ArchitecturePage";
import { ReviewPage } from "../pages/ReviewPage";
import { SettingsPage } from "../pages/SettingsPage";
import { GlobalShortcuts } from "./GlobalShortcuts";
import { settingsStore } from "../features/settings/settingsStore";
import { reviewStore } from "../features/review/reviewStore";
import { repositoryHistoryStore } from "../features/repositories/repositoryHistoryStore";
import { projectStore } from "../features/project/projectStore";
import { openRepository } from "../features/review/repositoryController";
import { trackRepository } from "../features/review/liveReviewController";
import { updaterStore } from "../features/updater/updaterStore";

const PatternsPage = lazy(() => import("../pages/PatternsPage"));

const Shell: ParentComponent = (props) => {
  return (
    <div class="app-shell" style={{ "--font-size": `${settingsStore.settings().fontSize}px` }}>
      <GlobalShortcuts />
      <div class="app-chrome">
        <AppHeader />
        <UpdateBanner />
      </div>
      {props.children}
    </div>
  );
};

export const App: Component = () => {
  createEffect(() => reviewStore.setDiffMode(settingsStore.settings().defaultDiffMode));
  createEffect(() => {
    const repositoryPath = projectStore.projectPath();
    if (repositoryPath) {
      void trackRepository(repositoryPath).catch((error) => {
        reviewStore.setError(error instanceof Error ? error.message : String(error));
      });
    }
  });
  onMount(() => {
    void updaterStore.loadCurrentVersion();
    const cancelAutoUpdateCheck = updaterStore.scheduleAutoCheckWhenVisible(
      () => settingsStore.settings().autoCheckUpdates,
    );
    onCleanup(cancelAutoUpdateCheck);

    const recent = repositoryHistoryStore.repositories()[0];
    if (recent && "__TAURI_INTERNALS__" in window) {
      projectStore.setProjectPath(recent.path);
      void openRepository(recent.path);
    }
  });
  return (
    <HashRouter root={Shell}>
      <Route path="/" component={ArchitecturePage} />
      <Route path="/patterns" component={PatternsPage} />
      <Route path="/understand" component={PatternsPage} />
      <Route path="/diff" component={ReviewPage} />
      <Route path="/settings" component={SettingsPage} />
    </HashRouter>
  );
};
