import type { Component } from "solid-js";
import { For, Show } from "solid-js";
import { repositoryHistoryStore } from "../../features/repositories/repositoryHistoryStore";
import { chooseRepository, openRepository } from "../../features/review/repositoryController";
import { reviewStore } from "../../features/review/reviewStore";
import { Icon } from "../common/Icon";

export const RepositoryMenu: Component = () => {
  let menu: HTMLDetailsElement | undefined;
  const currentName = () => reviewStore.repositoryPath()?.replace(/[\\/]$/, "").split(/[\\/]/).at(-1) ?? "Choose repository";

  return (
    <details class="repository-menu" ref={menu}>
      <summary title={reviewStore.repositoryPath() ?? "Choose repository"}>
        <span>{currentName()}</span>
        <Icon name="chevron-down" size={13} />
      </summary>
      <div class="repository-popover">
        <button type="button" class="repository-add" onClick={() => { menu!.open = false; void chooseRepository(); }}>
          <Icon name="plus" size={14} /> Open repository
        </button>
        <Show when={repositoryHistoryStore.repositories().length}>
          <div class="repository-list-label">Recent</div>
          <For each={repositoryHistoryStore.repositories()}>
            {(repository) => (
              <div class="repository-row" classList={{ active: repository.path === reviewStore.repositoryPath() }}>
                <button type="button" class="repository-select" onClick={() => { menu!.open = false; void openRepository(repository.path); }}>
                  <span>{repository.name}</span><small>{repository.path}</small>
                </button>
                <button type="button" class="repository-remove" aria-label={`Forget ${repository.name}`} title="Remove from recent repositories" onClick={() => repositoryHistoryStore.remove(repository.path)}>×</button>
              </div>
            )}
          </For>
        </Show>
      </div>
    </details>
  );
};
