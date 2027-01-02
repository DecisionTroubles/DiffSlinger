import type { Component } from "solid-js";
import { createSignal, For, Show } from "solid-js";
import { zoomToSymbol } from "../../features/explore/architectureStore";
import type { MethodDetails } from "../../features/explore/exploreTypes";

interface MethodDossierProps {
  details: MethodDetails;
  activeLine: number | null;
  onJumpToLine: (line: number) => void;
}

export const MethodDossier: Component<MethodDossierProps> = (props) => {
  const [expanded, setExpanded] = createSignal(true);
  const d = () => props.details;

  return (
    <section class="dossier" aria-label="Method summary and anatomy">
      <div class="dossier-top">
        <div class="dossier-lead">
          <p class="dossier-doc">{d().docComment ?? d().summary}</p>
          <div class="dossier-traits">
            <Show when={d().isAsync}>
              <span class="trait-pill accent">async</span>
            </Show>
            <Show when={d().isFallible}>
              <span class="trait-pill warn">fallible</span>
            </Show>
            <span class="trait-pill">{d().lineCount} lines</span>
            <Show when={d().guardCount > 0}>
              <span class="trait-pill">
                {d().guardCount} {d().guardCount === 1 ? "guard" : "guards"}
              </span>
            </Show>
            <Show when={d().branchCount > 0}>
              <span class="trait-pill">
                {d().branchCount} {d().branchCount === 1 ? "branch" : "branches"}
              </span>
            </Show>
          </div>
        </div>

        <button
          type="button"
          class="calm-quiet-btn"
          onClick={() => setExpanded((v) => !v)}
        >
          {expanded() ? "Hide details" : "Show details"}
        </button>
      </div>

      <Show when={expanded()}>
        <div class="dossier-body">
          <Show when={d().params.length > 0 || d().returnType || d().referencedTypes.length > 0}>
            <div class="dossier-contract">
              <Show when={d().params.length > 0}>
                <div class="dossier-kv">
                  <span class="dossier-k">Inputs</span>
                  <div class="dossier-v-list">
                    <For each={d().params}>
                      {(p) => (
                        <span class="param-chip">
                          <strong>{p.name}</strong>
                          <Show when={p.typeText}>
                            <small>: {p.typeText}</small>
                          </Show>
                        </span>
                      )}
                    </For>
                  </div>
                </div>
              </Show>

              <Show when={d().returnType}>
                <div class="dossier-kv">
                  <span class="dossier-k">Returns</span>
                  <code class="dossier-ret">{d().returnType}</code>
                </div>
              </Show>

              <Show when={d().referencedTypes.length > 0}>
                <div class="dossier-kv">
                  <span class="dossier-k">Types</span>
                  <div class="dossier-v-list">
                    <For each={d().referencedTypes}>
                      {(ty) => (
                        <button
                          type="button"
                          class="dossier-type-btn"
                          title={`Open ${ty.kind} ${ty.name} (${ty.relPath}:${ty.startLine})`}
                          onClick={() => void zoomToSymbol(ty.symbolId)}
                        >
                          <small>{ty.kind}</small>
                          <span>{ty.name}</span>
                        </button>
                      )}
                    </For>
                  </div>
                </div>
              </Show>
            </div>
          </Show>

          <Show when={d().steps.length > 0}>
            <div class="dossier-steps-wrap">
              <span class="dossier-k">What it does</span>
              <ol class="dossier-steps">
                <For each={d().steps}>
                  {(step, idx) => (
                    <li>
                      <button
                        type="button"
                        class="dossier-step"
                        classList={{
                          active: props.activeLine === step.line,
                          ipc: step.kind === "ipc",
                        }}
                        onClick={() => props.onJumpToLine(step.line)}
                        title={`Jump to line ${step.line}`}
                      >
                        <span class="step-num">{String(idx() + 1).padStart(2, "0")}</span>
                        <span class={`step-verb kind-${step.kind}`}>{step.verb}</span>
                        <span class="step-summary">{step.summary}</span>
                        <span class="step-line">L{step.line}</span>
                      </button>
                      <Show when={step.targetSymbolId !== null}>
                        <button
                          type="button"
                          class="step-open-btn"
                          title={`Open ${step.summary} (${step.targetPath ?? ""})`}
                          onClick={() =>
                            void zoomToSymbol(step.targetSymbolId!, {
                              edgeKind: step.edgeKind,
                            })
                          }
                        >
                          ↗
                        </button>
                      </Show>
                    </li>
                  )}
                </For>
              </ol>
            </div>
          </Show>
        </div>
      </Show>
    </section>
  );
};
