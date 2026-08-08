import type { Component } from "solid-js";
import { For, Show } from "solid-js";
import { repositoryHistoryStore } from "../../features/repositories/repositoryHistoryStore";
import { chooseRepository, openRepository } from "../../features/review/repositoryController";
import { reviewStore } from "../../features/review/reviewStore";
import { Icon } from "../common/Icon";

export const RepositoryMenu: Component = () => {
  let menu: HTMLDetailsElement | undefined;
  const currentName = () => reviewStore.repositoryPath()?.replace(/[\\/]$/, "").split(/[\\/]/).at(-1) ?? "Choose repository";
  const projectCount = () => repositoryHistoryStore.repositories().length;

  return (
    <details class="repository-menu" ref={menu}>
      <summary title={reviewStore.repositoryPath() ?? "Choose repository"}>
        <span class="repository-summary-copy">
          <strong>{currentName()}</strong>
          <small>{projectCount()} saved</small>
        </span>
        <Icon name="chevron-down" size={13} />
      </summary>
      <div class="repository-popover">
        <button type="button" class="repository-add" onClick={() => { menu!.open = false; void chooseRepository(); }}>
          <Icon name="plus" size={14} /> Open repository
        </button>
        <div class="repository-list-label">Saved projects · {projectCount()}</div>
        <Show when={projectCount() > 0} fallback={<div class="repository-empty">Opened projects appear here</div>}>
          <For each={repositoryHistoryStore.repositories()}>
            {(repository) => (
              <div class="repository-row" classList={{ active: repository.path.toLowerCase() === reviewStore.repositoryPath()?.toLowerCase() }}>
                <button type="button" class="repository-select" onClick={() => { menu!.open = false; void openRepository(repository.path); }}>
                  <span>{repository.name}</span><small>{repository.path}</small>
                </button>
                <button type="button" class="repository-remove" aria-label={`Forget ${repository.name}`} title="Remove from saved projects" onClick={() => repositoryHistoryStore.remove(repository.path)}>×</button>
              </div>
            )}
          </For>
        </Show>
      </div>
    </details>
  );
};
