import type { Component } from "solid-js";
import { createSignal, Show } from "solid-js";
import { ChangesSidebar } from "../components/sidebar/ChangesSidebar";
import { DiffToolbar } from "../components/diff/DiffToolbar";
import { DiffViewer } from "../components/diff/DiffViewer";
import { ThreadRail } from "../components/pockets/ThreadRail";
import { AIWorkspace } from "../components/pockets/AIWorkspace";
import { ThreadExplorer } from "../components/pockets/ThreadExplorer";
import { reviewStore } from "../features/review/reviewStore";
import { pocketStore } from "../features/pockets/pocketStore";
import { SidebarResizeHandle } from "../components/sidebar/SidebarResizeHandle";
import { CommitWorkspace } from "../components/history/CommitWorkspace";
import { FileMapWorkspace } from "../components/sidebar/FileMapWorkspace";

export const ReviewPage: Component = () => {
  const [sidebarWidth, setSidebarWidth] = createSignal(readSidebarWidth());
  const resizeSidebar = (width: number) => {
    setSidebarWidth(width);
    localStorage.setItem("diffslinger.sidebar-width", String(width));
  };

  return (
    <main
      class="review-layout"
      classList={{ "sidebar-closed": !reviewStore.sidebarOpen(), "pockets-open": pocketStore.panelOpen() }}
      style={`--sidebar-width: ${sidebarWidth()}px`}
    >
      <Show when={reviewStore.sidebarOpen()}>
        <ChangesSidebar />
        <SidebarResizeHandle width={sidebarWidth()} onWidthChange={resizeSidebar} />
      </Show>
      <section class="diff-workspace">
        <Show when={reviewStore.files.length > 0} fallback={<div class="empty-review"><strong>{reviewStore.repositoryPath() ? reviewStore.source.label : "Open a repository"}</strong><span>{reviewStore.repositoryPath() ? reviewStore.source.description : "Choose a repository from changes sidebar."}</span></div>}>
          <DiffToolbar />
          <DiffViewer />
        </Show>
      </section>
      <Show when={pocketStore.panelOpen()}><ThreadRail /></Show>
      <Show when={pocketStore.workspaceOpen()}><AIWorkspace /></Show>
      <Show when={pocketStore.explorerOpen()}><ThreadExplorer /></Show>
      <Show when={reviewStore.historyOpen()}><CommitWorkspace /></Show>
      <Show when={reviewStore.mapOpen()}><FileMapWorkspace /></Show>
    </main>
  );
};

function readSidebarWidth() {
  const saved = Number(localStorage.getItem("diffslinger.sidebar-width"));
  return Number.isFinite(saved) && saved >= 230 && saved <= 520 ? saved : 320;
}
