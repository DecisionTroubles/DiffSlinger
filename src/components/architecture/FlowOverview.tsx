import type { Component } from "solid-js";
import { createMemo, createSignal, For, Show } from "solid-js";
import {
  architectureStore,
  openSystemFlow,
} from "../../features/explore/architectureStore";

type FlowFilter = "all" | "ipc" | "data" | "ui";

export const FlowOverview: Component = () => {
  const [filter, setFilter] = createSignal<FlowFilter>("all");

  const visibleFlows = createMemo(() => {
    const all = architectureStore.flows();
    switch (filter()) {
      case "ipc":
        return all.filter((f) => f.hasBoundary);
      case "data":
        return all.filter((f) => f.sinks.some((s) => s === "SQLite" || s === "Git / OS" || s === "Filesystem" || s === "State"));
      case "ui":
        return all.filter((f) => f.layers.includes("UI View"));
      default:
        return all;
    }
  });

  const ipcCount = createMemo(() => architectureStore.flows().filter((f) => f.hasBoundary).length);

  return (
    <div class="arch-overview">
      <div class="arch-overview-inner">
        <header class="arch-hero">
          <div>
            <h1>{architectureStore.project()?.name} Architecture</h1>
            <p>
              End-to-end execution flows traced from entry points through controllers, IPC boundaries, and storage engines.
              Click any flow to crack it open down to nested control-flow pieces and live code.
            </p>
          </div>
          <Show when={architectureStore.project()}>
            {(proj) => (
              <div class="arch-hero-meta">
                <span>{architectureStore.flows().length} system flows</span>
                <span>·</span>
                <span>{proj().symbolCount} symbols</span>
                <span>·</span>
                <span>{proj().fileCount} files</span>
              </div>
            )}
          </Show>
        </header>

        <div class="arch-filter-row" role="tablist" aria-label="Filter system flows">
          <button type="button" role="tab" class="arch-pill" classList={{ active: filter() === "all" }} onClick={() => setFilter("all")}>
            All flows ({architectureStore.flows().length})
          </button>
          <Show when={ipcCount() > 0}>
            <button type="button" role="tab" class="arch-pill" classList={{ active: filter() === "ipc" }} onClick={() => setFilter("ipc")}>
              Cross-boundary IPC ({ipcCount()})
            </button>
          </Show>
          <button type="button" role="tab" class="arch-pill" classList={{ active: filter() === "data" }} onClick={() => setFilter("data")}>
            Data, Git &amp; State
          </button>
          <button type="button" role="tab" class="arch-pill" classList={{ active: filter() === "ui" }} onClick={() => setFilter("ui")}>
            UI triggered
          </button>
        </div>

        <Show
          when={visibleFlows().length > 0}
          fallback={
            <div class="arch-empty-inline">
              <strong>No flows match this filter</strong>
              <p>Try All flows or press <kbd>Ctrl+K</kbd> to open any function directly.</p>
            </div>
          }
        >
          <div class="flow-grid">
            <For each={visibleFlows()}>
              {(flow) => (
                <button
                  type="button"
                  class="flow-card"
                  classList={{ boundary: flow.hasBoundary }}
                  onClick={() => void openSystemFlow(flow)}
                >
                  <div class="flow-card-head">
                    <strong>{flow.title}</strong>
                    <div class="flow-badges">
                      <Show when={flow.hasBoundary}>
                        <span class="flow-badge ipc">IPC</span>
                      </Show>
                      <For each={flow.sinks.filter((s) => s !== "IPC").slice(0, 3)}>
                        {(sink) => <span class="flow-badge">{sink}</span>}
                      </For>
                    </div>
                  </div>

                  <p class="flow-summary">{flow.summary}</p>

                  <div class="flow-pipeline" aria-label="Execution pipeline">
                    <For each={flow.steps.slice(0, 5)}>
                      {(step, index) => (
                        <>
                          <Show when={index() > 0}>
                            <span class="pipe-arrow" classList={{ ipc: step.edgeKind === "crosses-boundary" }}>
                              {step.edgeKind === "crosses-boundary" ? "═IPC▶" : "→"}
                            </span>
                          </Show>
                          <span class="pipe-node" classList={{ command: step.kind === "command" }}>
                            <small>{step.layer}</small>
                            <span>{step.name}</span>
                          </span>
                        </>
                      )}
                    </For>
                    <Show when={flow.steps.length > 5}>
                      <span class="pipe-more">+{flow.steps.length - 5}</span>
                    </Show>
                  </div>
                </button>
              )}
            </For>
          </div>
        </Show>
      </div>
    </div>
  );
};
