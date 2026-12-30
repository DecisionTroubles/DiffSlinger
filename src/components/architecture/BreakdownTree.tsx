import type { Component } from "solid-js";
import { For, Show } from "solid-js";
import {
  architectureStore,
  focusSymbol,
} from "../../features/explore/architectureStore";
import type { BreakdownNode } from "../../features/explore/exploreTypes";

const KIND_LABEL: Record<string, string> = {
  guard: "GUARD",
  branch: "BRANCH",
  await: "AWAIT",
  "ipc-invoke": "IPC",
  call: "CALL",
  "state-write": "WRITE",
  "error-handle": "ERROR",
  return: "RETURN",
};

interface BreakdownTreeProps {
  nodes: BreakdownNode[];
  depth?: number;
}

export const BreakdownTree: Component<BreakdownTreeProps> = (props) => {
  const depth = () => props.depth ?? 0;

  return (
    <ul class="breakdown-list" classList={{ nested: depth() > 0 }}>
      <For each={props.nodes}>
        {(node) => {
          const isSelected = () => {
            const sel = architectureStore.selectedRange();
            return sel !== null && sel.startLine === node.startLine && sel.endLine === node.endLine;
          };
          const canStepInto = () => node.targetSymbolId !== null;
          const isBoundary = () => node.edgeKind === "crosses-boundary" || node.kind === "ipc-invoke";

          return (
            <li class="breakdown-item">
              <div
                class={`breakdown-row kind-${node.kind}`}
                classList={{ selected: isSelected(), connectable: canStepInto(), boundary: isBoundary() }}
                onPointerEnter={() =>
                  architectureStore.setHoveredRange({ startLine: node.startLine, endLine: node.endLine })
                }
                onPointerLeave={() => architectureStore.setHoveredRange(null)}
                onClick={() =>
                  architectureStore.setSelectedRange({ startLine: node.startLine, endLine: node.endLine })
                }
              >
                <span class={`bd-tag tag-${node.kind}`}>
                  {KIND_LABEL[node.kind] ?? node.kind.toUpperCase()}
                </span>
                <span class="bd-label" title={node.label}>{node.label}</span>
                <span class="bd-line">L{node.startLine}</span>
                <Show when={canStepInto()}>
                  <button
                    type="button"
                    class="bd-step-btn"
                    classList={{ ipc: isBoundary() }}
                    title={`Step into ${node.targetName ?? ""} (${node.targetPath ?? ""})`}
                    onClick={(event) => {
                      event.stopPropagation();
                      if (node.targetSymbolId !== null) {
                        void focusSymbol(node.targetSymbolId, true, node.edgeKind);
                      }
                    }}
                  >
                    {isBoundary() ? `IPC → ${node.targetName}` : `→ ${node.targetName}`}
                  </button>
                </Show>
                <Show when={!canStepInto() && node.resolution && node.resolution !== "resolved"}>
                  <span class="bd-res">{node.resolution}</span>
                </Show>
              </div>
              <Show when={node.children.length > 0}>
                <BreakdownTree nodes={node.children} depth={depth() + 1} />
              </Show>
            </li>
          );
        }}
      </For>
    </ul>
  );
};
