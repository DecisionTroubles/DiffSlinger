import type { Component } from "solid-js";
import { Show } from "solid-js";
import { ChangesSidebar } from "../components/sidebar/ChangesSidebar";
import { DiffToolbar } from "../components/diff/DiffToolbar";
import { DiffViewer } from "../components/diff/DiffViewer";
import { ThreadRail } from "../components/pockets/ThreadRail";
import { AIWorkspace } from "../components/pockets/AIWorkspace";
import { ThreadExplorer } from "../components/pockets/ThreadExplorer";
import { reviewStore } from "../features/review/reviewStore";
import { pocketStore } from "../features/pockets/pocketStore";

export const ReviewPage: Component = () => (
  <main class="review-layout" classList={{ "sidebar-closed": !reviewStore.sidebarOpen(), "pockets-open": pocketStore.panelOpen() }}>
    <Show when={reviewStore.sidebarOpen()}><ChangesSidebar /></Show>
    <section class="diff-workspace">
      <Show when={reviewStore.files.length > 0} fallback={<div class="empty-review"><strong>{reviewStore.repositoryPath() ? reviewStore.source.label : "Open a repository"}</strong><span>{reviewStore.repositoryPath() ? reviewStore.source.description : "Choose a repository from changes sidebar."}</span></div>}>
        <DiffToolbar />
        <DiffViewer />
      </Show>
    </section>
    <Show when={pocketStore.panelOpen()}><ThreadRail /></Show>
    <Show when={pocketStore.workspaceOpen()}><AIWorkspace /></Show>
    <Show when={pocketStore.explorerOpen()}><ThreadExplorer /></Show>
  </main>
);
