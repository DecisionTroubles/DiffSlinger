import type { Component } from "solid-js";
import { createEffect } from "solid-js";
import { HashRouter, Route } from "@solidjs/router";
import { AppHeader } from "../components/shell/AppHeader";
import { ReviewPage } from "../pages/ReviewPage";
import { SettingsPage } from "../pages/SettingsPage";
import { GlobalShortcuts } from "./GlobalShortcuts";
import { settingsStore } from "../features/settings/settingsStore";
import { reviewStore } from "../features/review/reviewStore";

export const App: Component = () => {
  createEffect(() => reviewStore.setDiffMode(settingsStore.settings().defaultDiffMode));
  return (
    <HashRouter root={(props) => <div class="app-shell"><GlobalShortcuts /><AppHeader />{props.children}</div>}>
      <Route path="/" component={ReviewPage} />
      <Route path="/settings" component={SettingsPage} />
    </HashRouter>
  );
};
