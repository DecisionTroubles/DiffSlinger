import type { Component } from "solid-js";
import { createMemo, createUniqueId, For, Show } from "solid-js";
import type { ChangedFile } from "../../domain/review";
import { reviewStore } from "../../features/review/reviewStore";
import { selectReviewFile } from "../../features/review/repositoryController";
import { buildFileGroups, type FileGroupNode } from "../../lib/fileGrouping";
import { IconButton } from "../common/IconButton";
import { WorkspaceOverlay } from "../common/WorkspaceOverlay";

function baseName(path: string): string {
  return path.split(/[\\/]/).at(-1) ?? path;
}

function ratioOf(file: Pick<ChangedFile, "additions" | "deletions">): string {
  const churn = file.additions + file.deletions;
  return churn === 0 ? "0.500" : (file.additions / churn).toFixed(3);
}

export const FileMapWorkspace: Component = () => {
  const repositoryName = () => reviewStore.repositoryPath()?.replace(/[\\/]+$/, "").split(/[\\/]/).at(-1) ?? "Repository";
  const groups = createMemo(() => buildFileGroups(reviewStore.files.map((file) => file.path), reviewStore.files));
  const close = () => reviewStore.setMapOpen(false);

  const pick = async (path: string) => {
    const file = reviewStore.files.find((entry) => entry.path === path);
    if (!file) return;
    close();
    await selectReviewFile(file.id);
  };

  const TileButton: Component<{ file: ChangedFile }> = (props) => {
    const tileId = createUniqueId();
    return (
      <button
        type="button"
        tabIndex={-1}
        class="map-tile"
        classList={{ viewed: reviewStore.viewedFiles().has(props.file.id), active: reviewStore.selectedFileId() === props.file.id }}
        style={{
          "--churn": `${Math.max(1, props.file.additions + props.file.deletions)}`,
          "--ratio": ratioOf(props.file),
        }}
        title={`${props.file.path}  +${props.file.additions} −${props.file.deletions}`}
        aria-label={`Review ${props.file.path}`}
        data-tile={tileId}
        onClick={() => void pick(props.file.path)}
      >
        <span class="map-tile-name">{baseName(props.file.path)}</span>
        <span class="map-tile-stats"><span class="addition">+{props.file.additions}</span><span class="deletion">−{props.file.deletions}</span></span>
        <Show when={reviewStore.viewedFiles().has(props.file.id)}><span class="map-tile-viewed">✓</span></Show>
      </button>
    );
  };

  const renderNode = (node: FileGroupNode) => (
    <>
      <For each={node.children}>{(child) => (
        <div class="map-subgroup">
          <span class="map-subgroup-name">{child.name}/</span>
          {renderTiles(child)}
        </div>
      )}</For>
      <div class="map-tiles">
        <For each={node.files}>{(file) => <TileButton file={file} />}</For>
      </div>
    </>
  );

  const renderTiles = (node: FileGroupNode) => renderNode(node);

  return (
    <WorkspaceOverlay label="Project change map" class="map-workspace" onClose={close}>
      <header class="history-header">
        <div><span>CHANGE MAP</span><h1>{repositoryName()}</h1></div>
        <IconButton icon="close" label="Close change map" onClick={close} />
      </header>
      <Show
        when={reviewStore.files.length > 0}
        fallback={<div class="map-empty">No changed files in the current source.</div>}
      >
        <div class="map-grid">
          <For each={groups()}>
            {(group) => (
              <section class="map-group">
                <header class="map-group-header">
                  <strong>{group.name}</strong>
                  <span>{group.stats.files} files</span>
                  <span class="addition">+{group.stats.additions}</span>
                  <span class="deletion">−{group.stats.deletions}</span>
                </header>
                <div class="map-group-body">{renderNode(group)}</div>
              </section>
            )}
          </For>
        </div>
      </Show>
    </WorkspaceOverlay>
  );
};
