import type { Component } from "solid-js";
import { createMemo, createSignal, For, Show } from "solid-js";
import {
  architectureStore,
  editCodeNote,
  navigateToNote,
  removeCodeNote,
} from "../../features/explore/architectureStore";
import type { CodeNote, NoteKind } from "../../features/explore/exploreTypes";

const KIND_FILTERS: ("all" | NoteKind)[] = ["all", "insight", "question", "warning", "todo"];

export const NotesDrawer: Component = () => {
  const [query, setQuery] = createSignal("");
  const [kindFilter, setKindFilter] = createSignal<"all" | NoteKind>("all");
  const [editingId, setEditingId] = createSignal<number | null>(null);
  const [editBody, setEditBody] = createSignal("");
  const [editKind, setEditKind] = createSignal<NoteKind>("insight");

  const filtered = createMemo(() => {
    const q = query().trim().toLowerCase();
    const kf = kindFilter();
    return architectureStore.codeNotes().filter((n) => {
      if (kf !== "all" && n.kind !== kf) return false;
      if (!q) return true;
      const hay = `${n.body} ${n.relPath ?? ""} ${n.modulePath ?? ""} ${n.symbolQualifiedName ?? ""}`.toLowerCase();
      return hay.includes(q);
    });
  });

  function locationLabel(n: CodeNote): string {
    if (n.anchorKind === "module") {
      return n.modulePath ?? "module";
    }
    const file = n.relPath?.split("/").at(-1) ?? n.modulePath ?? "";
    if (n.anchorKind === "line" && n.startLine !== null) {
      const range =
        n.endLine && n.endLine > n.startLine
          ? `L${n.startLine}–${n.endLine}`
          : `L${n.startLine}`;
      return `${file} · ${n.symbolQualifiedName ?? ""} ${range}`.trim();
    }
    if (n.symbolQualifiedName) {
      return `${n.symbolQualifiedName} · ${file}`;
    }
    return file;
  }

  function startEdit(note: CodeNote) {
    setEditingId(note.id);
    setEditBody(note.body);
    setEditKind(note.kind);
  }

  async function saveEdit(id: number) {
    await editCodeNote(id, editKind(), editBody());
    setEditingId(null);
  }

  return (
    <aside class="notes-drawer" aria-label="Project code notes navigator">
      <header class="notes-drawer-head">
        <strong>Notes ({architectureStore.codeNotes().length})</strong>
        <button
          type="button"
          class="peek-btn"
          aria-label="Close notes drawer"
          onClick={() => architectureStore.setNotesDrawerOpen(false)}
        >
          ×
        </button>
      </header>

      <div class="notes-drawer-controls">
        <input
          type="search"
          class="notes-search"
          value={query()}
          onInput={(e) => setQuery(e.currentTarget.value)}
          placeholder="Search notes, symbols, files…"
        />
        <div class="notes-filter-row">
          <For each={KIND_FILTERS}>
            {(k) => (
              <button
                type="button"
                class={`note-kind-btn kind-${k}`}
                classList={{ active: kindFilter() === k }}
                onClick={() => setKindFilter(k)}
              >
                {k}
              </button>
            )}
          </For>
        </div>
      </div>

      <div class="notes-drawer-list">
        <Show
          when={filtered().length > 0}
          fallback={
            <div class="notes-empty">
              No notes yet. Click any <strong>line number</strong> in code, add a{" "}
              <strong>symbol note</strong>, or click <strong>+ Note on module</strong>.
            </div>
          }
        >
          <For each={filtered()}>
            {(note) => (
              <div class={`drawer-note-card kind-${note.kind}`}>
                <div class="drawer-note-top">
                  <span class={`note-tag kind-${note.kind}`}>{note.kind}</span>
                  <span class="note-scope">{note.anchorKind}</span>
                  <div class="drawer-note-actions">
                    <button type="button" class="peek-btn" onClick={() => startEdit(note)}>
                      Edit
                    </button>
                    <button
                      type="button"
                      class="peek-btn"
                      onClick={() => void removeCodeNote(note.id)}
                    >
                      ×
                    </button>
                  </div>
                </div>

                <Show
                  when={editingId() === note.id}
                  fallback={
                    <button
                      type="button"
                      class="drawer-note-jump"
                      onClick={() => void navigateToNote(note)}
                    >
                      <p class="drawer-note-body">{note.body}</p>
                      <small class="drawer-note-loc">{locationLabel(note)} →</small>
                    </button>
                  }
                >
                  <div class="drawer-edit-form">
                    <div class="note-kind-pills">
                      {(["insight", "question", "warning", "todo"] as NoteKind[]).map((k) => (
                        <button
                          type="button"
                          class={`note-kind-btn kind-${k}`}
                          classList={{ active: editKind() === k }}
                          onClick={() => setEditKind(k)}
                        >
                          {k}
                        </button>
                      ))}
                    </div>
                    <textarea
                      class="ctx-note"
                      rows={3}
                      value={editBody()}
                      onInput={(e) => setEditBody(e.currentTarget.value)}
                    />
                    <div class="drawer-edit-btns">
                      <button
                        type="button"
                        class="calm-quiet-btn active"
                        onClick={() => void saveEdit(note.id)}
                      >
                        Save
                      </button>
                      <button
                        type="button"
                        class="calm-quiet-btn"
                        onClick={() => setEditingId(null)}
                      >
                        Cancel
                      </button>
                    </div>
                  </div>
                </Show>
              </div>
            )}
          </For>
        </Show>
      </div>
    </aside>
  );
};
