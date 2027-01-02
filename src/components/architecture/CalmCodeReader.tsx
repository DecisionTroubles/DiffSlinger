import type { Component } from "solid-js";
import { createEffect, createMemo, createSignal, For, onCleanup, Show } from "solid-js";
import {
  addCodeNote,
  architectureStore,
  removeCodeNote,
  tracePathsToActiveSymbol,
  updateReadingMark,
  zoomToSymbol,
} from "../../features/explore/architectureStore";
import type {
  CodeNote,
  InlineCallSite,
  NoteKind,
  TrailNode,
} from "../../features/explore/exploreTypes";
import { loadCodeSnippet, type CachedSnippet } from "../../features/explore/snippetCache";
import { settingsStore } from "../../features/settings/settingsStore";
import { linkLineTokens } from "../../lib/codeLineLinks";
import { groupInlineCallsByLine } from "../../lib/readerTrail";
import { openInNeovim } from "../../services/desktop";
import { InlinePeekDrawer } from "./InlinePeekDrawer";
import { MethodDossier } from "./MethodDossier";

const DEFAULT_CAP = 420;
const NOTE_KINDS: NoteKind[] = ["insight", "question", "warning", "todo"];

const MiniTrailBranch: Component<{
  parentId: string | null;
  byParent: Map<string | null, TrailNode[]>;
  depth: number;
}> = (props) => {
  const items = () => props.byParent.get(props.parentId) ?? [];
  return (
    <Show when={items().length > 0}>
      <ul class="outline-list">
        <For each={items()}>
          {(node) => (
            <li>
              <button
                type="button"
                class="outline-item"
                classList={{ active: architectureStore.activeTrailId() === node.id }}
                style={{ "padding-left": `${8 + props.depth * 11}px` }}
                title={`${node.relPath}:${node.startLine}`}
                onClick={() => {
                  architectureStore.setActiveTrailId(node.id);
                  void zoomToSymbol(node.symbolId);
                }}
              >
                <Show when={node.edgeKind === "crosses-boundary"}>
                  <span class="xray-ipc-tag">IPC</span>
                </Show>
                <span class="outline-name">{node.name}</span>
              </button>
              <MiniTrailBranch
                parentId={node.id}
                byParent={props.byParent}
                depth={props.depth + 1}
              />
            </li>
          )}
        </For>
      </ul>
    </Show>
  );
};

export const CalmCodeReader: Component = () => {
  const [snippet, setSnippet] = createSignal<CachedSnippet | null>(null);
  const [loading, setLoading] = createSignal(true);
  const [showAllLines, setShowAllLines] = createSignal(false);
  const [peeks, setPeeks] = createSignal<Map<string, InlineCallSite>>(new Map());
  const [lineNoteRange, setLineNoteRange] = createSignal<{ start: number; end: number } | null>(null);
  const [lineNoteKind, setLineNoteKind] = createSignal<NoteKind>("insight");
  const [lineNoteBody, setLineNoteBody] = createSignal("");
  const [symNoteKind, setSymNoteKind] = createSignal<NoteKind>("insight");
  const [symNoteBody, setSymNoteBody] = createSignal("");
  const lineRefs = new Map<number, HTMLDivElement>();

  const data = () => architectureStore.activeSymbol();

  createEffect(() => {
    void data();
    setPeeks(new Map());
    setShowAllLines(false);
    setLineNoteRange(null);
    lineRefs.clear();
  });

  createEffect(() => {
    const proj = architectureStore.project();
    const current = data();
    const unlimited = showAllLines();
    if (!proj || !current) return;
    let active = true;
    setLoading(true);
    const sym = current.symbol;
    const end = unlimited ? sym.endLine : Math.min(sym.endLine, sym.startLine + DEFAULT_CAP);
    void loadCodeSnippet(proj.id, sym.fileId, sym.startLine, end, (hi) => {
      if (active) setSnippet(hi);
    })
      .then((initial) => {
        if (active) {
          setSnippet(initial);
          setLoading(false);
          const targetLine = architectureStore.highlightedLine();
          if (targetLine !== null) {
            window.requestAnimationFrame(() => {
              lineRefs.get(targetLine)?.scrollIntoView({ block: "center", behavior: "smooth" });
            });
          }
        }
      })
      .catch(() => {
        if (active) setLoading(false);
      });
    onCleanup(() => {
      active = false;
    });
  });

  function jumpToLine(line: number) {
    architectureStore.setHighlightedLine(line);
    lineRefs.get(line)?.scrollIntoView({ block: "center", behavior: "smooth" });
  }

  const callsByLine = createMemo(() => groupInlineCallsByLine(data()?.inlineCalls ?? []));
  const signalSet = createMemo(() => new Set(data()?.signalLines ?? []));

  const lineNotesByEndLine = createMemo(() => {
    const rel = data()?.symbol.relPath;
    const map = new Map<number, CodeNote[]>();
    if (!rel) return map;
    for (const n of architectureStore.codeNotes()) {
      if (n.anchorKind === "line" && n.relPath === rel && n.startLine !== null) {
        const anchor = n.endLine ?? n.startLine;
        const list = map.get(anchor) ?? [];
        list.push(n);
        map.set(anchor, list);
      }
    }
    return map;
  });

  const symbolNotes = createMemo(() => {
    const cur = data();
    if (!cur) return [];
    return architectureStore
      .codeNotes()
      .filter(
        (n) =>
          n.anchorKind === "symbol" &&
          (n.symbolId === cur.symbol.symbolId ||
            (n.relPath === cur.symbol.relPath &&
              n.symbolQualifiedName === cur.symbol.qualifiedName)),
      );
  });

  const trailByParent = createMemo(() => {
    const map = new Map<string | null, TrailNode[]>();
    for (const node of architectureStore.trailNodes()) {
      const list = map.get(node.parentId);
      if (list) list.push(node);
      else map.set(node.parentId, [node]);
    }
    return map;
  });

  function onLineNumberClick(lineNo: number, shiftKey: boolean) {
    const cur = lineNoteRange();
    if (shiftKey && cur) {
      setLineNoteRange({
        start: Math.min(cur.start, lineNo),
        end: Math.max(cur.start, lineNo),
      });
    } else if (cur && cur.start === lineNo && cur.end === lineNo) {
      setLineNoteRange(null);
    } else {
      setLineNoteRange({ start: lineNo, end: lineNo });
      setLineNoteBody("");
    }
  }

  async function saveLineNote() {
    const cur = data();
    const range = lineNoteRange();
    const clean = lineNoteBody().trim();
    if (!cur || !range || !clean) return;
    await addCodeNote({
      anchorKind: "line",
      modulePath: architectureStore.activeModulePath(),
      relPath: cur.symbol.relPath,
      symbolId: cur.symbol.symbolId,
      startLine: range.start,
      endLine: range.end,
      kind: lineNoteKind(),
      body: clean,
    });
    setLineNoteBody("");
    setLineNoteRange(null);
  }

  async function saveSymbolNote() {
    const cur = data();
    const clean = symNoteBody().trim();
    if (!cur || !clean) return;
    await addCodeNote({
      anchorKind: "symbol",
      modulePath: architectureStore.activeModulePath(),
      relPath: cur.symbol.relPath,
      symbolId: cur.symbol.symbolId,
      startLine: cur.symbol.startLine,
      endLine: cur.symbol.startLine,
      kind: symNoteKind(),
      body: clean,
    });
    setSymNoteBody("");
  }

  function togglePeek(lineNo: number, call: InlineCallSite, shiftKey: boolean) {
    if (shiftKey) {
      void zoomToSymbol(call.targetSymbolId, { edgeKind: call.edgeKind });
      return;
    }
    const key = `${lineNo}:${call.targetSymbolId}`;
    setPeeks((prev) => {
      const next = new Map(prev);
      if (next.has(key)) next.delete(key);
      else next.set(key, call);
      return next;
    });
  }

  async function openEditor() {
    const root = architectureStore.project()?.rootPath;
    const sym = data()?.symbol;
    if (!root || !sym) return;
    const settings = settingsStore.settings();
    await openInNeovim(
      root,
      sym.relPath,
      sym.startLine,
      settings.neovimCommand,
      settings.neovimServerAddress,
    );
  }

  return (
    <Show when={data()} fallback={<div class="arch-muted">Select any symbol to read.</div>}>
      {(loaded) => {
        const sym = () => loaded().symbol;
        const isTruncated = () =>
          !showAllLines() && sym().endLine - sym().startLine > DEFAULT_CAP;

        return (
          <div class="calm-reader">
            <aside class="calm-left" aria-label="File outline and trail">
              <div class="calm-rail-section">
                <div class="calm-rail-title">In this file</div>
                <ul class="outline-list">
                  <For each={architectureStore.fileSymbols()}>
                    {(item) => {
                      const isRead = () =>
                        Boolean(architectureStore.readingMarks().get(item.id)?.understood);
                      return (
                        <li>
                          <button
                            type="button"
                            class="outline-item"
                            classList={{ active: item.id === sym().symbolId }}
                            onClick={() => void zoomToSymbol(item.id)}
                            title={item.signature}
                          >
                            <span class="outline-name">{item.name}</span>
                            <Show when={isRead()}>
                              <span class="bp-check">✓</span>
                            </Show>
                          </button>
                        </li>
                      );
                    }}
                  </For>
                </ul>
              </div>

              <Show when={architectureStore.trailNodes().length > 1}>
                <div class="calm-rail-section trail">
                  <div class="calm-rail-title">Trail</div>
                  <MiniTrailBranch
                    parentId={null}
                    byParent={trailByParent()}
                    depth={0}
                  />
                </div>
              </Show>
            </aside>

            <section class="calm-center" aria-label="Source code">
              <header class="calm-code-bar">
                <div class="calm-code-meta">
                  <strong>{sym().qualifiedName}</strong>
                  <span class="calm-file-loc">
                    {sym().relPath}:{sym().startLine}–{sym().endLine}
                  </span>
                </div>

                <div class="calm-code-actions">
                  <span class="calm-line-hint">Click any line # to annotate</span>
                  <button
                    type="button"
                    class="calm-quiet-btn"
                    classList={{ active: architectureStore.signalFocus() }}
                    title="Softly dim boilerplate lines so calls, guards, and state changes stand out"
                    onClick={() => architectureStore.setSignalFocus((v) => !v)}
                  >
                    Signal focus
                  </button>
                  <button
                    type="button"
                    class="calm-quiet-btn"
                    classList={{ read: loaded().understood }}
                    title="Mark this symbol understood"
                    onClick={() =>
                      void updateReadingMark(
                        sym().symbolId,
                        !loaded().understood,
                        loaded().note,
                      )
                    }
                  >
                    {loaded().understood ? "Read ✓" : "Mark read"}
                  </button>
                  <button
                    type="button"
                    class="calm-quiet-btn"
                    onClick={() => void openEditor()}
                    title="Open in Neovim"
                  >
                    Neovim
                  </button>
                </div>
              </header>

              <div class="calm-code-scroll">
                <MethodDossier
                  details={loaded().details}
                  activeLine={architectureStore.highlightedLine()}
                  onJumpToLine={jumpToLine}
                />

                <Show when={!loading() && snippet()} fallback={<div class="arch-muted">Loading source…</div>}>
                  {(code) => {
                    const lines = () => code().span.content.split("\n");
                    return (
                      <div class="calm-code-lines main">
                        <For each={lines()}>
                          {(line, idx) => {
                            const lineNo = () => code().span.startLine + idx();
                            const lineCalls = () => callsByLine().get(lineNo()) ?? [];
                            const lineNotes = () => lineNotesByEndLine().get(lineNo()) ?? [];
                            const segments = () =>
                              linkLineTokens(line, code().tokens?.[idx()], lineCalls());
                            const inSymbol = () =>
                              lineNo() >= sym().startLine && lineNo() <= sym().endLine;
                            const isDimmed = () =>
                              architectureStore.signalFocus() &&
                              inSymbol() &&
                              !signalSet().has(lineNo());
                            const inNoteSelection = () => {
                              const r = lineNoteRange();
                              return r !== null && lineNo() >= r.start && lineNo() <= r.end;
                            };

                            return (
                              <>
                                <div
                                  ref={(el) => lineRefs.set(lineNo(), el)}
                                  class="calm-line"
                                  classList={{
                                    outside: !inSymbol(),
                                    dimmed: isDimmed(),
                                    focused:
                                      architectureStore.highlightedLine() === lineNo() ||
                                      inNoteSelection(),
                                  }}
                                >
                                  <button
                                    type="button"
                                    class="calm-lineno-btn"
                                    classList={{ hasnote: lineNotes().length > 0 }}
                                    title="Click to attach a note to this line (Shift+Click to select a range)"
                                    onClick={(e) => onLineNumberClick(lineNo(), e.shiftKey)}
                                  >
                                    {lineNo()}
                                  </button>
                                  <code class="calm-text">
                                    <For each={segments()}>
                                      {(seg) =>
                                        seg.call ? (
                                          <button
                                            type="button"
                                            class="code-link"
                                            classList={{
                                              ipc: seg.call.edgeKind === "crosses-boundary",
                                              open: peeks().has(
                                                `${lineNo()}:${seg.call.targetSymbolId}`,
                                              ),
                                            }}
                                            style={{ color: seg.color }}
                                            title={`Click to peek ${seg.call.targetQualifiedName} (${seg.call.targetPath}) · Shift+Click to open`}
                                            onClick={(e) =>
                                              togglePeek(lineNo(), seg.call!, e.shiftKey)
                                            }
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

                                <For each={lineNotes()}>
                                  {(note) => (
                                    <div class={`line-note-inline kind-${note.kind}`}>
                                      <span class={`note-tag kind-${note.kind}`}>{note.kind}</span>
                                      <Show
                                        when={
                                          note.startLine !== null &&
                                          note.endLine !== null &&
                                          note.endLine > note.startLine
                                        }
                                      >
                                        <span class="note-range">
                                          L{note.startLine}–{note.endLine}
                                        </span>
                                      </Show>
                                      <span class="inline-note-body">{note.body}</span>
                                      <button
                                        type="button"
                                        class="peek-btn"
                                        title="Delete note"
                                        onClick={() => void removeCodeNote(note.id)}
                                      >
                                        ×
                                      </button>
                                    </div>
                                  )}
                                </For>

                                <Show when={lineNoteRange()?.end === lineNo()}>
                                  <div class="line-note-composer">
                                    <span class="note-range">
                                      {lineNoteRange()!.start === lineNoteRange()!.end
                                        ? `L${lineNoteRange()!.start}`
                                        : `L${lineNoteRange()!.start}–${lineNoteRange()!.end}`}
                                    </span>
                                    <div class="note-kind-pills">
                                      <For each={NOTE_KINDS}>
                                        {(k) => (
                                          <button
                                            type="button"
                                            class={`note-kind-btn kind-${k}`}
                                            classList={{ active: lineNoteKind() === k }}
                                            onClick={() => setLineNoteKind(k)}
                                          >
                                            {k}
                                          </button>
                                        )}
                                      </For>
                                    </div>
                                    <input
                                      type="text"
                                      value={lineNoteBody()}
                                      onInput={(e) => setLineNoteBody(e.currentTarget.value)}
                                      onKeyDown={(e) => {
                                        if (e.key === "Enter") void saveLineNote();
                                        if (e.key === "Escape") setLineNoteRange(null);
                                      }}
                                      placeholder="Annotate this line (Enter to save)…"
                                    />
                                    <button
                                      type="button"
                                      class="calm-quiet-btn active"
                                      onClick={() => void saveLineNote()}
                                    >
                                      Save
                                    </button>
                                    <button
                                      type="button"
                                      class="peek-btn"
                                      onClick={() => setLineNoteRange(null)}
                                    >
                                      ×
                                    </button>
                                  </div>
                                </Show>

                                <For each={lineCalls()}>
                                  {(call) => {
                                    const key = () => `${lineNo()}:${call.targetSymbolId}`;
                                    return (
                                      <Show when={peeks().has(key())}>
                                        <InlinePeekDrawer
                                          symbolId={call.targetSymbolId}
                                          edgeKind={call.edgeKind}
                                          depth={1}
                                          onClose={() => togglePeek(lineNo(), call, false)}
                                        />
                                      </Show>
                                    );
                                  }}
                                </For>
                              </>
                            );
                          }}
                        </For>

                        <Show when={isTruncated()}>
                          <button
                            type="button"
                            class="calm-expand-btn"
                            onClick={() => setShowAllLines(true)}
                          >
                            Show remaining {sym().endLine - sym().startLine - DEFAULT_CAP} lines
                          </button>
                        </Show>
                      </div>
                    );
                  }}
                </Show>
              </div>
            </section>

            <aside class="calm-right" aria-label="Symbol relationships and notes">
              <Show when={loaded().callers.length > 0}>
                <div class="ctx-block">
                  <div class="calm-rail-title">Called by ({loaded().callers.length})</div>
                  <div class="ctx-list">
                    <For each={loaded().callers.slice(0, 10)}>
                      {(caller) => (
                        <button
                          type="button"
                          class="ctx-item"
                          title={`${caller.relPath}:${caller.startLine}`}
                          onClick={() =>
                            void zoomToSymbol(caller.symbolId, { edgeKind: caller.edgeKind })
                          }
                        >
                          <span>← {caller.name}</span>
                          <small>{caller.relPath.split("/").at(-1)}</small>
                        </button>
                      )}
                    </For>
                  </div>
                </div>
              </Show>

              <Show when={loaded().callees.length > 0}>
                <div class="ctx-block">
                  <div class="calm-rail-title">Calls ({loaded().callees.length})</div>
                  <div class="ctx-list">
                    <For each={loaded().callees.slice(0, 14)}>
                      {(callee) => (
                        <button
                          type="button"
                          class="ctx-item"
                          classList={{ ipc: callee.edgeKind === "crosses-boundary" }}
                          title={`${callee.relPath}:${callee.startLine}`}
                          onClick={() =>
                            void zoomToSymbol(callee.symbolId, { edgeKind: callee.edgeKind })
                          }
                        >
                          <span>
                            {callee.edgeKind === "crosses-boundary" ? "IPC → " : "→ "}
                            {callee.name}
                          </span>
                          <small>{callee.relPath.split("/").at(-1)}</small>
                        </button>
                      )}
                    </For>
                  </div>
                </div>
              </Show>

              <Show when={loaded().sinks.length > 0}>
                <div class="ctx-block">
                  <div class="calm-rail-title">Touches</div>
                  <div class="ctx-sinks">{loaded().sinks.join(" · ")}</div>
                </div>
              </Show>

              <div class="ctx-block">
                <div class="calm-rail-title">Entry paths</div>
                <Show
                  when={architectureStore.upstreamPaths()}
                  fallback={
                    <button
                      type="button"
                      class="calm-quiet-btn full"
                      disabled={architectureStore.loadingPaths()}
                      onClick={() => void tracePathsToActiveSymbol()}
                    >
                      {architectureStore.loadingPaths()
                        ? "Tracing…"
                        : "Trace how execution reaches here"}
                    </button>
                  }
                >
                  {(res) => (
                    <Show
                      when={res().paths.length > 0}
                      fallback={<div class="ctx-muted">Top-level entry (no upstream callers).</div>}
                    >
                      <div class="ctx-paths">
                        <For each={res().paths.slice(0, 4)}>
                          {(path) => (
                            <div class="ctx-path">
                              <For each={path.steps}>
                                {(step, i) => (
                                  <>
                                    <Show when={i() > 0}>
                                      <span class="ctx-arrow">
                                        {step.edgeKind === "crosses-boundary" ? "═IPC▶" : "→"}
                                      </span>
                                    </Show>
                                    <button
                                      type="button"
                                      class="ctx-step-link"
                                      onClick={() => void zoomToSymbol(step.symbolId)}
                                    >
                                      {step.name}
                                    </button>
                                  </>
                                )}
                              </For>
                            </div>
                          )}
                        </For>
                      </div>
                    </Show>
                  )}
                </Show>
              </div>

              <div class="ctx-block">
                <div class="calm-rail-title">Symbol notes ({symbolNotes().length})</div>
                <For each={symbolNotes()}>
                  {(note) => (
                    <div class={`ctx-note-item kind-${note.kind}`}>
                      <div class="ctx-note-item-top">
                        <span class={`note-tag kind-${note.kind}`}>{note.kind}</span>
                        <button
                          type="button"
                          class="peek-btn"
                          onClick={() => void removeCodeNote(note.id)}
                        >
                          ×
                        </button>
                      </div>
                      <p>{note.body}</p>
                    </div>
                  )}
                </For>

                <div class="ctx-note-composer">
                  <div class="note-kind-pills">
                    <For each={NOTE_KINDS}>
                      {(k) => (
                        <button
                          type="button"
                          class={`note-kind-btn kind-${k}`}
                          classList={{ active: symNoteKind() === k }}
                          onClick={() => setSymNoteKind(k)}
                        >
                          {k}
                        </button>
                      )}
                    </For>
                  </div>
                  <textarea
                    class="ctx-note"
                    rows={2}
                    value={symNoteBody()}
                    onInput={(e) => setSymNoteBody(e.currentTarget.value)}
                    onKeyDown={(e) => {
                      if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
                        void saveSymbolNote();
                      }
                    }}
                    placeholder="Add a note about this method…"
                  />
                  <Show when={symNoteBody().trim().length > 0}>
                    <button
                      type="button"
                      class="calm-quiet-btn active full"
                      onClick={() => void saveSymbolNote()}
                    >
                      Add note
                    </button>
                  </Show>
                </div>
              </div>
            </aside>
          </div>
        );
      }}
    </Show>
  );
};
