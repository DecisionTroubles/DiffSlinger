import { createEffect, createResource, createSignal, For, Match, onCleanup, Show, Switch } from "solid-js";
import { catalogError, searchIdeas, type IdeaSummary } from "../features/knowledge/catalog";
import { OccurrenceDetail } from "../features/knowledge/OccurrenceDetail";
import "../styles/knowledge.css";

export default function UnderstandPage() {
  const [input, setInput] = createSignal("");
  const [query, setQuery] = createSignal("");
  const [view, setView] = createSignal<"ideas" | "map">("ideas");
  const [selected, setSelected] = createSignal<IdeaSummary>();
  const isDesktop = "__TAURI_INTERNALS__" in window;
  const [results, { refetch }] = createResource(() => isDesktop && { query: query() }, (request) => searchIdeas(request.query));

  createEffect(() => {
    const value = input().trim();
    const timer = window.setTimeout(() => setQuery(value), 150);
    onCleanup(() => window.clearTimeout(timer));
  });

  return (
    <main class="knowledge-page">
      <header class="knowledge-intro">
        <h1>Understand DiffSlinger</h1>
        <p>See how DiffSlinger reviews code changes and captures agent checkpoints. Each idea links to the code that implements it.</p>
      </header>
      <Show when={isDesktop} fallback={<p>Open Understand in the desktop app to read the local catalog.</p>}>
        <div class="knowledge-controls">
          <label class="knowledge-search">
            Search the catalog
            <input type="search" value={input()} onInput={(event) => setInput(event.currentTarget.value)}
              placeholder="Try “keep old results off the screen”" />
          </label>
          <div class="segmented" role="group" aria-label="Catalog view">
            <button type="button" classList={{ active: view() === "ideas" }} aria-pressed={view() === "ideas"}
              onClick={() => setView("ideas")}>Ideas</button>
            <button type="button" classList={{ active: view() === "map" }} aria-pressed={view() === "map"}
              onClick={() => setView("map")}>Map</button>
          </div>
        </div>
        <Switch>
          <Match when={results.error}>
            <p role="alert">{catalogError(results.error)}</p>
            <button type="button" class="knowledge-button" onClick={() => void refetch()}>Retry</button>
          </Match>
          <Match when={results.loading && results.state === "pending"}>
            <p role="status">Loading catalog…</p>
          </Match>
          <Match when={results.state === "ready" || results.state === "refreshing"}>
            <div class="knowledge-layout">
              <section aria-label={view() === "ideas" ? "Ideas" : "Behavior map"} aria-busy={results.loading}>
                <Show when={results.latest?.length} fallback={<p role="status">No matching ideas.</p>}>
                  <Show when={view() === "ideas"} fallback={
                    <div class="knowledge-map">
                      <strong>DiffSlinger</strong>
                      <For each={results.latest}>
                        {(idea) => (
                          <details open={selected()?.occurrenceId === idea.occurrenceId}>
                            <summary>{idea.behavior}</summary>
                            <button type="button" class="knowledge-button" aria-pressed={selected()?.occurrenceId === idea.occurrenceId}
                              onClick={() => setSelected(idea)}>{idea.title}</button>
                          </details>
                        )}
                      </For>
                    </div>
                  }>
                    <div class="knowledge-grid">
                      <For each={results.latest}>
                        {(idea) => (
                          <button type="button" class="knowledge-card" aria-pressed={selected()?.occurrenceId === idea.occurrenceId}
                            onClick={() => setSelected(idea)}>
                            <span class="knowledge-label">{idea.kind} · {idea.scale}</span>
                            <strong>{idea.title}</strong>
                            <span>{idea.consequence}</span>
                          </button>
                        )}
                      </For>
                    </div>
                  </Show>
                </Show>
              </section>
              <Show when={selected()} keyed>{(idea) => <OccurrenceDetail idea={idea} />}</Show>
            </div>
          </Match>
        </Switch>
      </Show>
    </main>
  );
}
