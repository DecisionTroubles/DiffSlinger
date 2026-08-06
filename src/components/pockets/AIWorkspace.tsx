import type { Component } from "solid-js";
import { createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { pocketStore } from "../../features/pockets/pocketStore";
import { askPocket } from "../../features/pockets/explanationController";
import { IconButton } from "../common/IconButton";
import { MarkdownContent } from "./MarkdownContent";

type WorkspaceTab = "conversation" | "context";

export const AIWorkspace: Component = () => {
  const [tab, setTab] = createSignal<WorkspaceTab>("conversation");

  onMount(() => {
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape") pocketStore.setWorkspaceOpen(false);
    };
    window.addEventListener("keydown", closeOnEscape);
    onCleanup(() => window.removeEventListener("keydown", closeOnEscape));
  });

  return (
    <div class="ai-overlay" role="presentation" onMouseDown={(event) => {
      if (event.target === event.currentTarget) pocketStore.setWorkspaceOpen(false);
    }}>
      <Show when={pocketStore.activePocket()}>
        {(pocket) => (
          <section class="ai-workspace" role="dialog" aria-modal="true" aria-label="AI review workspace">
            <header class="ai-workspace-header">
              <div class="ai-breadcrumb">
                <span>{pocket().sourceLabel ?? pocket().sourceId}</span>
                <span>/</span>
                <strong>{pocket().filePath ?? pocket().anchor.fileId}</strong>
                <Show when={(pocket().scope ?? "selection") === "selection"}>
                  <span>/ Lines {pocket().anchor.startLine}–{pocket().anchor.endLine}</span>
                </Show>
              </div>
              <IconButton icon="close" label="Close AI workspace" onClick={() => pocketStore.setWorkspaceOpen(false)} />
            </header>

            <nav class="ai-workspace-tabs" aria-label="AI workspace view">
              <button classList={{ active: tab() === "conversation" }} onClick={() => setTab("conversation")}>Conversation</button>
              <button classList={{ active: tab() === "context" }} onClick={() => setTab("context")}>Diff context</button>
            </nav>

            <Show when={tab() === "conversation"} fallback={<pre class="ai-context">{pocket().context ?? "Context unavailable for this older thread."}</pre>}>
              <div class="ai-conversation">
                <div class="ai-thread-heading">
                  <span>{(pocket().scope ?? "selection") === "file" ? "FILE EXPLANATION" : "SELECTED CHANGES"}</span>
                  <h1>{pocket().title}</h1>
                </div>
                <div class="ai-messages">
                  <For each={pocket().messages}>
                    {(message) => (
                      <article class={`ai-message ${message.role}`}>
                        <span>{message.role === "user" ? "You" : "Codex"}</span>
                        <MarkdownContent content={message.content} />
                      </article>
                    )}
                  </For>
                </div>
                <div class="ai-quick-actions">
                  <button onClick={() => askPocket(pocket().id, "Explain the execution flow in more detail.")}>Execution flow</button>
                  <button onClick={() => askPocket(pocket().id, "What edge cases or regressions should I review?")}>Find risks</button>
                  <button onClick={() => askPocket(pocket().id, "Which tests should cover this change?")}>Test impact</button>
                </div>
              </div>
            </Show>

            <form class="ai-follow-up" onSubmit={(event) => {
              event.preventDefault();
              const form = event.currentTarget;
              const content = String(new FormData(form).get("message") ?? "").trim();
              if (!content) return;
              askPocket(pocket().id, content);
              form.reset();
            }}>
              <input name="message" placeholder="Ask about this diff…" aria-label="Ask follow-up about this diff" autofocus />
              <button type="submit">Send</button>
            </form>
          </section>
        )}
      </Show>
    </div>
  );
};
