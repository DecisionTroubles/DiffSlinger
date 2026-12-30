import type { Component } from "solid-js";
import { createEffect, createSignal, For, onCleanup, Show } from "solid-js";
import { architectureStore } from "../../features/explore/architectureStore";
import type { FlowStep } from "../../features/explore/exploreTypes";
import { loadCodeSnippet, type CachedSnippet } from "../../features/explore/snippetCache";
import { settingsStore } from "../../features/settings/settingsStore";
import { openInNeovim } from "../../services/desktop";

interface SyncedCodePaneProps {
  symbol: FlowStep;
}

export const SyncedCodePane: Component<SyncedCodePaneProps> = (props) => {
  const [snippet, setSnippet] = createSignal<CachedSnippet | null>(null);
  const [loading, setLoading] = createSignal(true);
  const [error, setError] = createSignal<string | null>(null);
  const lineRefs = new Map<number, HTMLDivElement>();

  createEffect(() => {
    const project = architectureStore.project();
    const sym = props.symbol;
    if (!project) return;
    let active = true;
    setLoading(true);
    setError(null);
    const cappedEnd = Math.min(sym.endLine, sym.startLine + 200);
    void loadCodeSnippet(project.id, sym.fileId, sym.startLine, cappedEnd, (highlighted) => {
      if (active) setSnippet(highlighted);
    })
      .then((initial) => {
        if (active) {
          setSnippet(initial);
          setLoading(false);
        }
      })
      .catch((err) => {
        if (active) {
          setError(err instanceof Error ? err.message : String(err));
          setLoading(false);
        }
      });
    onCleanup(() => {
      active = false;
      lineRefs.clear();
    });
  });

  // Scroll smoothly to the selected breakdown node's exact source line.
  createEffect(() => {
    const range = architectureStore.selectedRange();
    if (!range) return;
    const target = lineRefs.get(range.startLine);
    target?.scrollIntoView({ block: "center", behavior: "smooth" });
  });

  const activeRange = () => architectureStore.hoveredRange() ?? architectureStore.selectedRange();

  async function openEditor() {
    const root = architectureStore.project()?.rootPath;
    if (!root) return;
    const settings = settingsStore.settings();
    const line = activeRange()?.startLine ?? props.symbol.startLine;
    await openInNeovim(root, props.symbol.relPath, line, settings.neovimCommand, settings.neovimServerAddress);
  }

  return (
    <section class="synced-code-pane" aria-label="Synchronized source code">
      <header class="synced-code-head">
        <span class="synced-code-path" title={props.symbol.relPath}>
          {props.symbol.relPath}
          <small>:{props.symbol.startLine}–{props.symbol.endLine}</small>
        </span>
        <button type="button" class="arch-btn" onClick={() => void openEditor()} title="Open line in Neovim">
          Open in Neovim
        </button>
      </header>

      <div class="synced-code-body">
        <Show when={!loading()} fallback={<div class="arch-muted">Loading source…</div>}>
          <Show when={!error()} fallback={<div class="arch-muted error">{error()}</div>}>
            <Show when={snippet()}>
              {(loaded) => {
                const lines = () => loaded().span.content.split("\n");
                return (
                  <div class="synced-code-lines">
                    <For each={lines()}>
                      {(line, idx) => {
                        const lineNo = () => loaded().span.startLine + idx();
                        const tokens = () => loaded().tokens?.[idx()];
                        const range = () => activeRange();
                        const isFocused = () => {
                          const r = range();
                          return r !== null && lineNo() >= r.startLine && lineNo() <= r.endLine;
                        };
                        const inSymbol = () =>
                          lineNo() >= props.symbol.startLine && lineNo() <= props.symbol.endLine;

                        return (
                          <div
                            ref={(el) => lineRefs.set(lineNo(), el)}
                            class="synced-line"
                            classList={{
                              active: isFocused(),
                              outside: !inSymbol(),
                            }}
                          >
                            <span class="synced-lineno">{lineNo()}</span>
                            <code>
                              <Show when={tokens() && tokens()!.length > 0} fallback={line || " "}>
                                <For each={tokens()}>
                                  {(token) => <span style={{ color: token.color }}>{token.content}</span>}
                                </For>
                              </Show>
                            </code>
                          </div>
                        );
                      }}
                    </For>
                  </div>
                );
              }}
            </Show>
          </Show>
        </Show>
      </div>
    </section>
  );
};
