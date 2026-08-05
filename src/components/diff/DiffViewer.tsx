import type { Component } from "solid-js";
import { createMemo, createSignal, For, Show } from "solid-js";
import { createVirtualizer } from "@tanstack/solid-virtual";
import type { PocketAnchor } from "../../domain/pocket";
import { reviewStore } from "../../features/review/reviewStore";
import { pocketStore } from "../../features/pockets/pocketStore";
import { DiffRow } from "./DiffRow";
import { SelectionComposer } from "./SelectionComposer";
import { syntaxStore } from "../../features/syntax/syntaxStore";

interface RowSelection {
  startIndex: number;
  endIndex: number;
}

export const DiffViewer: Component = () => {
  const [scrollElement, setScrollElement] = createSignal<HTMLDivElement>();
  const [selection, setSelection] = createSignal<RowSelection | null>(null);
  const rows = () => reviewStore.rows;

  const virtualizer = createVirtualizer({
    get count() { return rows().length; },
    getScrollElement: () => scrollElement() ?? null,
    estimateSize: () => 25,
    initialRect: { width: 1200, height: 800 },
    overscan: 16,
  });

  const selectedIds = createMemo(() => {
    const value = selection();
    if (!value) return new Set<string>();
    return new Set(rows().slice(value.startIndex, value.endIndex + 1).map((row) => row.id));
  });

  function captureSelection() {
    const nativeSelection = window.getSelection();
    if (!nativeSelection || nativeSelection.isCollapsed) return;
    const startElement = elementFromNode(nativeSelection.anchorNode)?.closest<HTMLElement>("[data-row-id]");
    const endElement = elementFromNode(nativeSelection.focusNode)?.closest<HTMLElement>("[data-row-id]");
    if (!startElement || !endElement) return;

    const first = rows().findIndex((row) => row.id === startElement.dataset.rowId);
    const last = rows().findIndex((row) => row.id === endElement.dataset.rowId);
    if (first < 0 || last < 0) return;
    setSelection({ startIndex: Math.min(first, last), endIndex: Math.max(first, last) });
  }

  function createPocket(question: string) {
    const value = selection();
    if (!value) return;
    const start = rows()[value.startIndex];
    const end = rows()[value.endIndex];
    if (!start || !end) {
      setSelection(null);
      return;
    }
    const lineValues = rows()
      .slice(value.startIndex, value.endIndex + 1)
      .flatMap((row) => [row.newLine, row.oldLine])
      .filter((line): line is number => line !== null);
    const anchor: PocketAnchor = {
      fileId: reviewStore.selectedFileId(),
      startRowId: start.id,
      endRowId: end.id,
      startLine: lineValues.length ? Math.min(...lineValues) : 0,
      endLine: lineValues.length ? Math.max(...lineValues) : 0,
      hunkId: start.hunkId,
    };
    const id = pocketStore.createPocket(reviewStore.source.id, anchor, question);
    pocketStore.addMessage(id, "assistant", "Explanation provider is not configured yet. This pocket and its exact code anchor were saved locally.");
    window.getSelection()?.removeAllRanges();
    setSelection(null);
  }

  const lineLabel = () => {
    const value = selection();
    if (!value) return "";
    const selected = rows().slice(value.startIndex, value.endIndex + 1);
    const lines = selected.flatMap((row) => [row.newLine, row.oldLine]).filter((line): line is number => line !== null);
    const min = Math.min(...lines);
    const max = Math.max(...lines);
    return min === max ? `Line ${min}` : `Lines ${min}–${max}`;
  };

  return (
    <div class="diff-viewport" ref={setScrollElement} onMouseUp={captureSelection}>
      <div class="virtual-diff" style={{ height: `${virtualizer.getTotalSize()}px` }}>
        <For each={virtualizer.getVirtualItems()}>
          {(virtualRow) => {
            const row = () => rows()[virtualRow.index];
            return (
              <Show when={row()}>
                {(currentRow) => {
                  const value = currentRow();
                  return (
                    <div
                      class="virtual-row"
                      style={{ transform: `translateY(${virtualRow.start}px)` }}
                      data-index={virtualRow.index}
                    >
                      <DiffRow
                        row={value}
                        mode={reviewStore.diffMode()}
                        pockets={pocketStore.pockets().filter((pocket) => pocket.anchor.fileId === reviewStore.selectedFileId() && pocket.anchor.endRowId === value.id)}
                        oldTokens={value.oldLine ? syntaxStore.oldLines()[value.oldLine - 1] : undefined}
                        newTokens={value.newLine ? syntaxStore.newLines()[value.newLine - 1] : undefined}
                        selected={selectedIds().has(value.id)}
                        onPocketClick={pocketStore.openPocket}
                      />
                    </div>
                  );
                }}
              </Show>
            );
          }}
        </For>
      </div>
      <Show when={selection()}>
        <SelectionComposer lineLabel={lineLabel()} onCancel={() => setSelection(null)} onSubmit={createPocket} />
      </Show>
      <div class="keyboard-hints"><kbd>J/K</kbd> files <kbd>E</kbd> explain <kbd>V</kbd> viewed</div>
    </div>
  );
};

function elementFromNode(node: Node | null): Element | null {
  if (!node) return null;
  return node.nodeType === Node.ELEMENT_NODE ? node as Element : node.parentElement;
}
