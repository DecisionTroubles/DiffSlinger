import type { Component } from "solid-js";
import { For, Show } from "solid-js";
import {
  architectureStore,
  backToOverview,
  focusSymbol,
} from "../../features/explore/architectureStore";
import { BreakdownTree } from "./BreakdownTree";
import { SyncedCodePane } from "./SyncedCodePane";

export const FlowWorkspace: Component = () => {
  const breakdown = () => architectureStore.breakdown();

  return (
    <div class="flow-workspace">
      <header class="flow-spine-bar">
        <button type="button" class="arch-btn" onClick={() => backToOverview()} title="Back to all flows (Esc)">
          ← Flows
        </button>

        <nav class="spine-steps" aria-label="Connected execution flow">
          <For each={architectureStore.spine()}>
            {(step, index) => (
              <>
                <Show when={index() > 0}>
                  <span class="spine-connector" classList={{ ipc: step.edgeKind === "crosses-boundary" }}>
                    {step.edgeKind === "crosses-boundary" ? "═IPC▶" : "→"}
                  </span>
                </Show>
                <button
                  type="button"
                  class="spine-step"
                  classList={{
                    active: architectureStore.focusedSymbolId() === step.symbolId,
                    command: step.kind === "command",
                  }}
                  title={`${step.layer} · ${step.relPath}:${step.startLine}`}
                  onClick={() => void focusSymbol(step.symbolId, false)}
                >
                  <small>{step.layer}</small>
                  <strong>{step.name}</strong>
                </button>
              </>
            )}
          </For>
        </nav>
      </header>

      <Show
        when={breakdown()}
        fallback={<div class="arch-empty-inline">Loading function breakdown…</div>}
      >
        {(data) => (
          <div class="flow-split">
            <section class="breakdown-pane" aria-label="Architecture and control-flow breakdown">
              <div class="breakdown-symbol-head">
                <div class="breakdown-symbol-meta">
                  <span class="layer-chip" classList={{ command: data().symbol.kind === "command" }}>
                    {data().symbol.layer}
                  </span>
                  <span class="kind-chip">{data().symbol.kind}</span>
                  <span class="file-chip">{data().symbol.relPath}:{data().symbol.startLine}</span>
                </div>
                <h2>{data().symbol.qualifiedName}</h2>
                <Show when={data().signature}>
                  <code class="breakdown-sig">{data().signature}</code>
                </Show>
              </div>

              <Show when={data().callers.length > 0}>
                <div class="neighbor-strip">
                  <span class="neighbor-strip-label">Called by ({data().callers.length})</span>
                  <div class="neighbor-strip-chips">
                    <For each={data().callers.slice(0, 10)}>
                      {(caller) => (
                        <button
                          type="button"
                          class="neighbor-chip"
                          title={`${caller.relPath}:${caller.startLine}`}
                          onClick={() => void focusSymbol(caller.symbolId, true, caller.edgeKind)}
                        >
                          ← {caller.qualifiedName}
                        </button>
                      )}
                    </For>
                  </div>
                </div>
              </Show>

              <div class="breakdown-tree-section">
                <div class="breakdown-section-label">
                  Execution breakdown · hover any step to highlight its code, click calls to step in
                </div>
                <Show
                  when={data().nodes.length > 0}
                  fallback={
                    <div class="arch-muted">
                      Declaration or simple expression — inspect its full definition on the right.
                    </div>
                  }
                >
                  <BreakdownTree nodes={data().nodes} />
                </Show>
              </div>

              <Show when={data().callees.length > 0}>
                <div class="neighbor-strip">
                  <span class="neighbor-strip-label">Calls into ({data().callees.length})</span>
                  <div class="neighbor-strip-chips">
                    <For each={data().callees.slice(0, 12)}>
                      {(callee) => (
                        <button
                          type="button"
                          class="neighbor-chip"
                          classList={{ ipc: callee.edgeKind === "crosses-boundary" }}
                          title={`${callee.relPath}:${callee.startLine}`}
                          onClick={() => void focusSymbol(callee.symbolId, true, callee.edgeKind)}
                        >
                          {callee.edgeKind === "crosses-boundary" ? "IPC → " : "→ "}
                          {callee.qualifiedName}
                        </button>
                      )}
                    </For>
                  </div>
                </div>
              </Show>
            </section>

            <SyncedCodePane symbol={data().symbol} />
          </div>
        )}
      </Show>
    </div>
  );
};
