import type { Component } from "solid-js";
import { onCleanup, onMount } from "solid-js";
import { useLocation } from "@solidjs/router";
import { eventMatchesHotkey } from "../lib/hotkeys";
import { reviewStore } from "../features/review/reviewStore";
import { pocketStore } from "../features/pockets/pocketStore";
import { settingsStore } from "../features/settings/settingsStore";
import { chooseRepository, moveReviewFile, openCommitHistory, selectReviewSource } from "../features/review/repositoryController";
import { cycleSourceKind } from "../domain/reviewSources";

export const GlobalShortcuts: Component = () => {
  const location = useLocation();
  onMount(() => {
    const handleKeydown = (event: KeyboardEvent) => {
      if (location.pathname !== "/diff" || document.querySelector("dialog[open]")) return;
      if (event.ctrlKey && event.key === "Tab") {
        event.preventDefault();
        void selectReviewSource(cycleSourceKind(reviewStore.sourceKind(), event.shiftKey ? -1 : 1));
        return;
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "o") {
        event.preventDefault();
        void chooseRepository();
        return;
      }
      if (event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement || event.target instanceof HTMLSelectElement) return;
      const hotkeys = settingsStore.settings().hotkeys;
      if (eventMatchesHotkey(event, hotkeys.toggleSidebar)) reviewStore.setSidebarOpen((open) => !open);
      else if (eventMatchesHotkey(event, hotkeys.togglePockets)) pocketStore.setPanelOpen((open) => !open);
      else if (eventMatchesHotkey(event, hotkeys.openCommitHistory)) void openCommitHistory();
      else if (eventMatchesHotkey(event, hotkeys.openChangeMap)) reviewStore.setMapOpen(true);
      else if (eventMatchesHotkey(event, hotkeys.explainSelection)) window.dispatchEvent(new Event("diffslinger:explain-selection"));
      else if (eventMatchesHotkey(event, hotkeys.markViewed)) reviewStore.toggleViewed();
      else if (eventMatchesHotkey(event, hotkeys.nextFile)) void moveReviewFile(1);
      else if (eventMatchesHotkey(event, hotkeys.previousFile)) void moveReviewFile(-1);
      else return;
      event.preventDefault();
    };
    window.addEventListener("keydown", handleKeydown);
    onCleanup(() => window.removeEventListener("keydown", handleKeydown));
  });

  return null;
};
