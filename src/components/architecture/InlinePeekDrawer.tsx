import type { Component } from "solid-js";
import { createEffect, createMemo, createSignal, For, onCleanup, Show } from "solid-js";
import {
  architectureStore,
  fetchSymbolReader,
  zoomToSymbol,
} from "../../features/explore/architectureStore";
import type { InlineCallSite, SymbolReaderData } from "../../features/explore/exploreTypes";
import { loadCodeSnippet, type CachedSnippet } from "../../features/explore/snippetCache";
import { linkLineTokens } from "../../lib/codeLineLinks";
import { groupInlineCallsByLine } from "../../lib/readerTrail";

interface InlinePeekDrawerProps {
  symbolId: number;
  edgeKind: string | null;
  depth: number;
  onClose: () => void;
}

const MAX_PEEK_DEPTH = 3;

export const InlinePeekDrawer: Component<InlinePeekDrawerProps> = (props) => {
  const [data, setData] = createSignal<SymbolReaderData | null>(null);
  const [snippet, setSnippet] = createSignal<CachedSnippet | null>(null);
  const [nested, setNested] = createSignal<Map<string, InlineCallSite>>(new Map());

  createEffect(() => {
    const proj = architectureStore.project();
    const symId = props.symbolId;
    if (!proj) return;
    let active = true;
    void fetchSymbolReader(symId).then((loaded) => {
      if (!active || !loaded) return;
      setData(loaded);
      const end = Math.min(loaded.symbol.endLine, loaded.symbol.startLine + 140);
      void loadCodeSnippet(proj.id, loaded.symbol.fileId, loaded.symbol.startLine, end, (hi) => {
        if (active) setSnippet(hi);
      }).then((initial) => {
        if (active) setSnippet(initial);
      });
    });
    onCleanup(() => {
      active = false;
    });
  });

  const callsByLine = createMemo(() => groupInlineCallsByLine(data()?.inlineCalls ?? []));

  function onCallClick(lineNo: number, call: InlineCallSite, shiftKey: boolean) {
    if (shiftKey || props.depth >= MAX_PEEK_DEPTH) {
      void zoomToSymbol(call.targetSymbolId, { edgeKind: call.edgeKind });
      return;
    }
    const key = `${lineNo}:${call.targetSymbolId}`;
    setNested((prev) => {
      const next = new Map(prev);
      if (next.has(key)) next.delete(key);
      else next.set(key, call);
      return next;
    });
  }

  return (
    <div class="peek-drawer" classList={{ ipc: props.edgeKind === "crosses-boundary" }}>
      <div class="peek-head">
        <Show when={data()} fallback={<span class="peek-path">Loading…</span>}>
          {(d) => (
            <span class="peek-path">
              <Show when={props.edgeKind === "crosses-boundary"}>
                <span class="xray-ipc-tag">IPC</span>
              </Show>
              <strong>{d().symbol.qualifiedName}</strong>
              <small>
                {d().symbol.relPath}:{d().symbol.startLine}–{d().symbol.endLine}
              </small>
            </span>
          )}
        </Show>
        <div class="peek-actions">
          <button
            type="button"
            class="peek-btn"
            onClick={() => void zoomToSymbol(props.symbolId, { edgeKind: props.edgeKind })}
          >
            Open ↗
          </button>
          <button type="button" class="peek-btn" onClick={() => props.onClose()} aria-label="Close peek">
            ×
          </button>
        </div>
      </div>

      <Show when={snippet() && data()}>
        <div class="calm-code-lines">
          <For each={snippet()!.span.content.split("\n")}>
            {(line, idx) => {
              const lineNo = () => snippet()!.span.startLine + idx();
              const lineCalls = () => callsByLine().get(lineNo()) ?? [];
              const segments = () =>
                linkLineTokens(line, snippet()!.tokens?.[idx()], lineCalls());
              const inSymbol = () =>
                lineNo() >= data()!.symbol.startLine && lineNo() <= data()!.symbol.endLine;

              return (
                <>
                  <div class="calm-line" classList={{ outside: !inSymbol() }}>
                    <span class="calm-lineno">{lineNo()}</span>
                    <code class="calm-text">
                      <For each={segments()}>
                        {(seg) =>
                          seg.call ? (
                            <button
                              type="button"
                              class="code-link"
                              classList={{ ipc: seg.call.edgeKind === "crosses-boundary" }}
                              style={{ color: seg.color }}
                              title={`Click to peek ${seg.call.targetQualifiedName} (${seg.call.targetPath}) · Shift+Click to open`}
                              onClick={(e) => onCallClick(lineNo(), seg.call!, e.shiftKey)}
                            >
                              {seg.text}
                            </button>
                          ) : (
                            <span style={{ color: seg.color }}>{seg.text}</span>
                          )
                        }
                      </For>
                    </code>
                  </div>
                  <For each={lineCalls()}>
                    {(call) => {
                      const key = () => `${lineNo()}:${call.targetSymbolId}`;
                      return (
                        <Show when={nested().has(key())}>
                          <InlinePeekDrawer
                            symbolId={call.targetSymbolId}
                            edgeKind={call.edgeKind}
                            depth={props.depth + 1}
                            onClose={() => onCallClick(lineNo(), call, false)}
                          />
                        </Show>
                      );
                    }}
                  </For>
                </>
              );
            }}
          </For>
        </div>
      </Show>
    </div>
  );
};
