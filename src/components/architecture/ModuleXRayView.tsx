import type { Component } from "solid-js";
import { createMemo, createSignal, For, Show } from "solid-js";
import {
  addCodeNote,
  architectureStore,
  removeCodeNote,
  zoomToModule,
  zoomToSymbol,
} from "../../features/explore/architectureStore";
import type { NoteKind } from "../../features/explore/exploreTypes";

const NOTE_KINDS: NoteKind[] = ["insight", "question", "warning", "todo"];

export const ModuleXRayView: Component = () => {
  const [hoveredSymId, setHoveredSymId] = createSignal<number | null>(null);
  const [addingNote, setAddingNote] = createSignal(false);
  const [noteKind, setNoteKind] = createSignal<NoteKind>("insight");
  const [noteBody, setNoteBody] = createSignal("");

  const xray = () => architectureStore.moduleXRay();

  const moduleNotes = createMemo(() => {
    const path = xray()?.path;
    if (!path) return [];
    return architectureStore
      .codeNotes()
      .filter((n) => n.anchorKind === "module" && n.modulePath === path);
  });

  const relatedSymIds = createMemo(() => {
    const h = hoveredSymId();
    const data = xray();
    if (h === null || !data) return null;
    const targets = new Set<number>();
    const callers = new Set<number>();
    for (const file of data.files) {
      for (const fn of file.functions) {
        if (fn.id === h) {
          for (const c of fn.calls) targets.add(c.symbolId);
        } else if (fn.calls.some((c) => c.symbolId === h)) {
          callers.add(fn.id);
        }
      }
    }
    return { targets, callers };
  });

  function symRel(id: number): "self" | "caller" | "callee" | "dim" | "normal" {
    const h = hoveredSymId();
    const rel = relatedSymIds();
    if (h === null || !rel) return "normal";
    if (id === h) return "self";
    if (rel.callers.has(id)) return "caller";
    if (rel.targets.has(id)) return "callee";
    return "dim";
  }

  async function saveModuleNote() {
    const data = xray();
    const clean = noteBody().trim();
    if (!data || !clean) return;
    await addCodeNote({
      anchorKind: "module",
      modulePath: data.path,
      kind: noteKind(),
      body: clean,
    });
    setNoteBody("");
    setAddingNote(false);
  }

  return (
    <div class="xray-view">
      <Show when={xray()} fallback={<div class="arch-muted">Loading module…</div>}>
        {(data) => (
          <div class="xray-inner">
            <header class="xray-head">
              <div>
                <div class="xray-layer">
                  {data().layer} · {data().fileCount} files · {data().symbolCount} symbols
                </div>
                <h1>{data().label}</h1>
                <Show when={data().description}>
                  <p class="xray-desc">{data().description}</p>
                </Show>
              </div>

              <div class="xray-neighbors">
                <button
                  type="button"
                  class="calm-quiet-btn"
                  onClick={() => setAddingNote((v) => !v)}
                >
                  + Note on module
                </button>

                <Show when={data().incoming.length > 0}>
                  <div class="xray-neighbor-group">
                    <span>Called by</span>
                    <For each={data().incoming.slice(0, 5)}>
                      {(link) => (
                        <button
                          type="button"
                          class="xray-mod-pill"
                          onClick={() => void zoomToModule(link.path)}
                        >
                          ← {link.label} <small>{link.edgeCount}</small>
                        </button>
                      )}
                    </For>
                  </div>
                </Show>

                <Show when={data().outgoing.length > 0}>
                  <div class="xray-neighbor-group">
                    <span>Calls into</span>
                    <For each={data().outgoing.slice(0, 5)}>
                      {(link) => (
                        <button
                          type="button"
                          class="xray-mod-pill"
                          classList={{ ipc: link.boundaryCount > 0 }}
                          onClick={() => void zoomToModule(link.path)}
                        >
                          {link.boundaryCount > 0 ? "IPC → " : "→ "}
                          {link.label} <small>{link.edgeCount}</small>
                        </button>
                      )}
                    </For>
                  </div>
                </Show>
              </div>
            </header>

            <Show when={addingNote() || moduleNotes().length > 0}>
              <section class="mod-notes-strip">
                <For each={moduleNotes()}>
                  {(note) => (
                    <div class={`inline-note-card kind-${note.kind}`}>
                      <span class={`note-tag kind-${note.kind}`}>{note.kind}</span>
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

                <Show when={addingNote()}>
                  <div class="inline-note-composer">
                    <div class="note-kind-pills">
                      <For each={NOTE_KINDS}>
                        {(k) => (
                          <button
                            type="button"
                            class={`note-kind-btn kind-${k}`}
                            classList={{ active: noteKind() === k }}
                            onClick={() => setNoteKind(k)}
                          >
                            {k}
                          </button>
                        )}
                      </For>
                    </div>
                    <input
                      type="text"
                      value={noteBody()}
                      onInput={(e) => setNoteBody(e.currentTarget.value)}
                      onKeyDown={(e) => {
                        if (e.key === "Enter") void saveModuleNote();
                        if (e.key === "Escape") setAddingNote(false);
                      }}
                      placeholder={`Write a note about ${data().label}…`}
                    />
                    <button
                      type="button"
                      class="calm-quiet-btn active"
                      onClick={() => void saveModuleNote()}
                    >
                      Save
                    </button>
                  </div>
                </Show>
              </section>
            </Show>

            <Show when={data().submodules.length > 0}>
              <section class="xray-submodules">
                <div class="xray-sub-head">
                  Sub-modules ({data().submodules.length}) · click to drill deeper
                </div>
                <div class="xray-sub-grid">
                  <For each={data().submodules}>
                    {(sub) => (
                      <button
                        type="button"
                        class="xray-sub-card"
                        onClick={() => void zoomToModule(sub.path, true)}
                      >
                        <div class="bp-mod-top">
                          <strong class="bp-mod-name">{sub.label}/</strong>
                          <span class="bp-mod-counts">
                            {sub.fileCount}f · {sub.symbolCount}s
                          </span>
                        </div>
                        <Show when={sub.keySymbols.length > 0}>
                          <div class="xray-sub-syms">{sub.keySymbols.join(" · ")}</div>
                        </Show>
                      </button>
                    )}
                  </For>
                </div>
              </section>
            </Show>

            <Show when={data().files.length > 0}>
              <div class="xray-file-grid">
                <For each={data().files}>
                  {(file) => {
                    const firstSymbolId = () =>
                      file.functions[0]?.id ?? file.types[0]?.id ?? null;

                    return (
                      <section class="xray-file-card">
                        <header class="xray-file-head">
                          <button
                            type="button"
                            class="xray-file-title"
                            title={file.relPath}
                            onClick={() => {
                              const id = firstSymbolId();
                              if (id !== null) void zoomToSymbol(id, { modulePath: data().path });
                            }}
                          >
                            <strong>{file.name}</strong>
                            <small>{file.functions.length + file.types.length} symbols</small>
                          </button>
                        </header>

                        <Show when={file.types.length > 0}>
                          <div class="xray-types-row">
                            <For each={file.types}>
                              {(ty) => (
                                <button
                                  type="button"
                                  class="xray-type-item"
                                  title={ty.signature}
                                  onClick={() =>
                                    void zoomToSymbol(ty.id, { modulePath: data().path })
                                  }
                                >
                                  <small>{ty.kind}</small>
                                  <span>{ty.name}</span>
                                </button>
                              )}
                            </For>
                          </div>
                        </Show>

                        <div class="xray-fn-list">
                          <Show
                            when={file.functions.length > 0}
                            fallback={
                              <Show when={file.types.length === 0}>
                                <div class="xray-empty-file">Declarations / config</div>
                              </Show>
                            }
                          >
                            <For each={file.functions}>
                              {(fn) => (
                                <button
                                  type="button"
                                  class={`xray-fn-row rel-${symRel(fn.id)}`}
                                  classList={{ understood: fn.understood, exported: fn.isExported }}
                                  title={`${fn.signature} (${file.relPath}:${fn.startLine})`}
                                  onPointerEnter={() => setHoveredSymId(fn.id)}
                                  onPointerLeave={() => setHoveredSymId(null)}
                                  onClick={() =>
                                    void zoomToSymbol(fn.id, { modulePath: data().path })
                                  }
                                >
                                  <div class="xray-fn-top">
                                    <span class="xray-fn-main">
                                      <Show when={fn.kind === "command"}>
                                        <span class="xray-ipc-tag">ENTRY</span>
                                      </Show>
                                      <Show when={fn.isAsync}>
                                        <span class="xray-async-tag">async</span>
                                      </Show>
                                      <span class="xray-fn-name">{fn.qualifiedName}</span>
                                      <span class="xray-fn-params">{fn.paramSummary}</span>
                                      <Show when={fn.returnType}>
                                        <span class="xray-fn-ret">→ {fn.returnType}</span>
                                      </Show>
                                      <Show when={fn.understood}>
                                        <span class="bp-check">✓</span>
                                      </Show>
                                    </span>
                                    <span class="xray-fn-lines">{fn.lineCount}L</span>
                                  </div>

                                  <Show when={fn.docExcerpt}>
                                    <div class="xray-fn-doc">{fn.docExcerpt}</div>
                                  </Show>

                                  <Show when={fn.calls.length > 0}>
                                    <div class="xray-fn-calls">
                                      → {fn.calls.slice(0, 4).map((c) => c.name).join(", ")}
                                      {fn.calls.length > 4 ? ` +${fn.calls.length - 4}` : ""}
                                    </div>
                                  </Show>
                                </button>
                              )}
                            </For>
                          </Show>
                        </div>
                      </section>
                    );
                  }}
                </For>
              </div>
            </Show>
          </div>
        )}
      </Show>
    </div>
  );
};
