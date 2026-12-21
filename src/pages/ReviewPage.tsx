import type { Component } from "solid-js";
import { createSignal, Match, Show, Switch } from "solid-js";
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
        <Show when={reviewStore.files.length}>
          <div>
            <DiffToolbar />
            <Show when={reviewStore.rows.length && reviewStore.error()}>
              <div class="repository-error" role="alert">{reviewStore.error()}</div>
            </Show>
          </div>
        </Show>
        <Switch fallback={<DiffViewer />}>
          <Match when={reviewStore.error() && !reviewStore.rows.length}>
            <div class="review-message" role="alert">{reviewStore.error()}</div>
          </Match>
          <Match when={reviewStore.loading() && !reviewStore.rows.length}>
            <div class="review-message" role="status">Loading changes…</div>
          </Match>
          <Match when={!reviewStore.files.length}>
            <div class="empty-review">
              <strong>{reviewStore.repositoryPath() ? reviewStore.source.label : "Open a repository"}</strong>
              <span>{!reviewStore.repositoryPath() ? "Choose a repository in the changes sidebar." :
                reviewStore.sourceKind() === "working-tree" ? "Working tree is clean." : reviewStore.source.description}</span>
            </div>
          </Match>
          <Match when={!reviewStore.rows.length}>
            <div class="review-message" role="status">No diff lines to display for this file.</div>
          </Match>
        </Switch>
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
