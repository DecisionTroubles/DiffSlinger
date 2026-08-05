import type { Component } from "solid-js";
import { onCleanup, onMount } from "solid-js";
import { eventMatchesHotkey } from "../lib/hotkeys";
import { reviewStore } from "../features/review/reviewStore";
import { pocketStore } from "../features/pockets/pocketStore";
import { settingsStore } from "../features/settings/settingsStore";
import { moveReviewFile } from "../features/review/repositoryController";

export const GlobalShortcuts: Component = () => {
  onMount(() => {
    const handleKeydown = (event: KeyboardEvent) => {
      if (event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement || event.target instanceof HTMLSelectElement) return;
      const hotkeys = settingsStore.settings().hotkeys;
      if (eventMatchesHotkey(event, hotkeys.toggleSidebar)) reviewStore.setSidebarOpen((open) => !open);
      else if (eventMatchesHotkey(event, hotkeys.togglePockets)) pocketStore.setPanelOpen((open) => !open);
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
