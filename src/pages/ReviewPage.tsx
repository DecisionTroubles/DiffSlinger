import type { Component } from "solid-js";
import { Show } from "solid-js";
import { ChangesSidebar } from "../components/sidebar/ChangesSidebar";
import { DiffToolbar } from "../components/diff/DiffToolbar";
import { DiffViewer } from "../components/diff/DiffViewer";
import { PocketTree } from "../components/pockets/PocketTree";
import { reviewStore } from "../features/review/reviewStore";
import { pocketStore } from "../features/pockets/pocketStore";

export const ReviewPage: Component = () => (
  <main class="review-layout" classList={{ "sidebar-closed": !reviewStore.sidebarOpen(), "pockets-open": pocketStore.panelOpen() }}>
    <Show when={reviewStore.sidebarOpen()}><ChangesSidebar /></Show>
    <section class="diff-workspace">
      <Show when={reviewStore.files.length > 0} fallback={<div class="empty-review"><strong>{reviewStore.repositoryPath() ? "No changed files" : "Open a repository"}</strong><span>{reviewStore.repositoryPath() ? "Open another repository or create a working-tree change." : "Use Open in the changes sidebar to begin."}</span></div>}>
        <DiffToolbar />
        <DiffViewer />
      </Show>
    </section>
    <Show when={pocketStore.panelOpen()}><PocketTree /></Show>
  </main>
);
