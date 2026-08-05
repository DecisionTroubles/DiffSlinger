import type { Component } from "solid-js";
import { For, Show } from "solid-js";
import { pocketStore } from "../../features/pockets/pocketStore";
import { reviewStore } from "../../features/review/reviewStore";
import { IconButton } from "../common/IconButton";

export const PocketTree: Component = () => (
  <aside class="pocket-panel" aria-label="Pocket conversations">
    <div class="pocket-header">
      <div><strong>Pockets</strong><span>{pocketStore.pockets().length}</span></div>
      <IconButton icon="close" label="Close pocket tree" onClick={() => pocketStore.setPanelOpen(false)} />
    </div>

    <div class="pocket-tree">
      <div class="tree-source">⌄ {reviewStore.source.label}</div>
      <For each={reviewStore.files}>
        {(file) => {
          const filePockets = () => pocketStore.pockets().filter((pocket) => pocket.anchor.fileId === file.id);
          return (
            <Show when={filePockets().length}>
              <div class="tree-file">{file.path}</div>
              <For each={filePockets()}>
                {(pocket) => (
                  <button
                    type="button"
                    class="tree-pocket"
                    classList={{ active: pocketStore.activePocketId() === pocket.id }}
                    onClick={() => {
                      reviewStore.setSelectedFileId(file.id);
                      pocketStore.openPocket(pocket.id);
                    }}
                  >
                    <span class={`status-dot ${pocket.status}`} />
                    <span><strong>{pocket.title}</strong><small>Lines {pocket.anchor.startLine}–{pocket.anchor.endLine} · {pocket.messages.length} messages</small></span>
                  </button>
                )}
              </For>
            </Show>
          );
        }}
      </For>
    </div>

    <Show when={pocketStore.activePocket()}>
      {(pocket) => <PocketConversation pocket={pocket()} />}
    </Show>
  </aside>
);

const PocketConversation: Component<{ pocket: NonNullable<ReturnType<typeof pocketStore.activePocket>> }> = (props) => (
  <section class="pocket-conversation">
    <div class="conversation-heading">
      <strong>{props.pocket.title}</strong>
      <span>Lines {props.pocket.anchor.startLine}–{props.pocket.anchor.endLine}</span>
    </div>
    <div class="messages">
      <For each={props.pocket.messages}>
        {(message) => (
          <article class={`message ${message.role}`}>
            <span>{message.role === "user" ? "You" : "AI"}</span>
            <p>{message.content}</p>
          </article>
        )}
      </For>
    </div>
    <form class="follow-up" onSubmit={(event) => {
      event.preventDefault();
      const form = event.currentTarget;
      const data = new FormData(form);
      const content = String(data.get("message") ?? "").trim();
      if (!content) return;
      pocketStore.addMessage(props.pocket.id, "user", content);
      form.reset();
    }}>
      <input name="message" placeholder="Ask follow-up…" aria-label="Ask follow-up" />
      <button type="submit">Send</button>
    </form>
  </section>
);

