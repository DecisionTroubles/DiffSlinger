import type { Component } from "solid-js";
import { createEffect, createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { createVirtualizer } from "@tanstack/solid-virtual";
import type { PocketAnchor } from "../../domain/pocket";
import type { DiffRow as DiffRowModelReview } from "../../domain/review";
import { reviewStore } from "../../features/review/reviewStore";
import { pocketStore } from "../../features/pockets/pocketStore";
import { DiffRow } from "./DiffRow";
import { syntaxStore } from "../../features/syntax/syntaxStore";
import { settingsStore } from "../../features/settings/settingsStore";
import { explainPocket } from "../../features/pockets/explanationController";
import { buildIntralineRanges, type TextRange } from "../../lib/intralineDiff";
import { initialDiffRowIndex } from "../../lib/diffNavigation";
import { createDiffViewportController, diffRowHeight } from "../../features/review/diffViewportController";

interface RowSelection {
  startIndex: number;
  endIndex: number;
}

interface RenderItem {
  left: DiffRowModelReview | null;
  right: DiffRowModelReview | null;
}

export const DiffViewer: Component = () => {
  const [scrollElement, setScrollElement] = createSignal<HTMLDivElement>();
  const [selection, setSelection] = createSignal<RowSelection | null>(null);
  const rows = () => reviewStore.rows;
  const fileStatus = () => reviewStore.selectedFile()?.status ?? "modified";
  const isSplit = () => reviewStore.diffMode() === "split";

  const renderItems = createMemo<RenderItem[]>(() => {
    const source = rows();
    if (!isSplit()) return source.map((row) => ({ left: row, right: null }));
    const items: RenderItem[] = [];
    let deletions: DiffRowModelReview[] = [];
    let additions: DiffRowModelReview[] = [];
    const flush = () => {
      const count = Math.max(deletions.length, additions.length);
      for (let index = 0; index < count; index += 1) {
        items.push({ left: deletions[index] ?? null, right: additions[index] ?? null });
      }
      deletions = [];
      additions = [];
    };
    for (const row of source) {
      if (row.kind === "deletion") deletions.push(row);
      else if (row.kind === "addition") additions.push(row);
      else {
        flush();
        items.push({ left: row, right: row });
      }
    }
    flush();
    return items;
  });
  const documentKey = () => `${reviewStore.source.id}:${reviewStore.selectedFileId()}:${reviewStore.diffMode()}`;
  const viewportController = createDiffViewportController(
    (callback) => window.requestAnimationFrame(callback),
    (frame) => window.cancelAnimationFrame(frame),
  );

  onMount(() => {
    window.addEventListener("diffslinger:explain-selection", explainCurrentContext);
    onCleanup(() => window.removeEventListener("diffslinger:explain-selection", explainCurrentContext));
  });

  const virtualizer = createVirtualizer({
    get count() { return renderItems().length; },
    getScrollElement: () => scrollElement() ?? null,
    estimateSize: () => diffRowHeight(settingsStore.settings().fontSize),
    getItemKey: (index) => {
      const item = renderItems()[index];
      return `${documentKey()}:${reviewStore.rowsRevision()}:${item?.left?.id ?? item?.right?.id ?? index}:${item?.right?.id ?? ""}`;
    },
    initialRect: { width: 1200, height: 800 },
    overscan: 16,
  });

  createEffect(() => {
    reviewStore.source.id;
    reviewStore.selectedFileId();
    setSelection(null);
    window.getSelection()?.removeAllRanges();
  });

  createEffect(() => {
    const status = fileStatus();
    const targetRowIndex = initialDiffRowIndex(rows(), status);
    const targetRowId = rows()[targetRowIndex]?.id;
    const itemIndex = targetRowId
      ? renderItems().findIndex((item) => item.left?.id === targetRowId || item.right?.id === targetRowId)
      : -1;
    viewportController.sync({
      documentKey: documentKey(),
      revision: reviewStore.rowsRevision(),
      rowCount: renderItems().length,
      targetIndex: Math.max(0, itemIndex),
      alignment: status === "added" ? "start" : "center",
    }, {
      resetOrigin: () => {
        const viewport = scrollElement();
        if (!viewport) return;
        viewport.scrollTop = 0;
        viewport.scrollLeft = 0;
      },
      resetMeasurements: () => virtualizer.measure(),
      hasVisibleChange: () => Boolean(scrollElement()?.querySelector(".split-side.addition, .split-side.deletion, .diff-row.addition, .diff-row.deletion")),
      scrollToIndex: (index, alignment) => virtualizer.scrollToIndex(index, { align: alignment }),
    });
  });

  onCleanup(() => viewportController.dispose());

  const selectedIds = createMemo(() => {
    const value = selection();
    if (!value) return new Set<string>();
    return new Set(rows().slice(value.startIndex, value.endIndex + 1).map((row) => row.id));
  });
  const intralineRanges = createMemo(() => fileStatus() === "modified"
    ? buildIntralineRanges(rows())
    : new Map<string, TextRange[]>());
  const contentWidth = createMemo(() => {
    const longestLine = rows().reduce((longest, row) => Math.max(longest, row.content.replace(/\t/g, "    ").length), 0);
    const codeWidth = longestLine * settingsStore.settings().fontSize * 0.62;
    if (reviewStore.diffMode() === "split") return Math.max(760, (codeWidth + 72) * 2);
    return Math.max(760, codeWidth + (fileStatus() === "modified" ? 124 : 78));
  });

  function captureSelection(): RowSelection | null {
    const nativeSelection = window.getSelection();
    if (!nativeSelection || nativeSelection.isCollapsed) return null;
    const startElement = elementFromNode(nativeSelection.anchorNode)?.closest<HTMLElement>("[data-row-id]");
    const endElement = elementFromNode(nativeSelection.focusNode)?.closest<HTMLElement>("[data-row-id]");
    if (!startElement || !endElement) return null;

    const first = rows().findIndex((row) => row.id === startElement.dataset.rowId);
    const last = rows().findIndex((row) => row.id === endElement.dataset.rowId);
    if (first < 0 || last < 0) return null;
    return { startIndex: Math.min(first, last), endIndex: Math.max(first, last) };
  }

  function selectNativeRows() {
    const nextSelection = captureSelection();
    setSelection(nextSelection);
  }

  function explainCurrentContext() {
    const nextSelection = captureSelection();
    if (nextSelection) setSelection(nextSelection);
    const selected = nextSelection ?? selection();
    createExplanation(selected);
  }

  function createExplanation(value: RowSelection | null) {
    const start = value ? rows()[value.startIndex] : rows()[0];
    const end = value ? rows()[value.endIndex] : rows().at(-1);
    if (!start || !end) {
      setSelection(null);
      return;
    }
    const lineValues = rows()
      .slice(value?.startIndex ?? 0, (value?.endIndex ?? rows().length - 1) + 1)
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
    const scope = value ? "selection" : "file";
    const context = buildDiffContext(value);
    const existing = pocketStore.pockets().find((pocket) =>
      pocket.sourceId === reviewStore.source.id
      && pocket.anchor.fileId === reviewStore.selectedFileId()
      && (pocket.scope ?? "selection") === scope
      && pocket.context === context
      && (scope === "file" || (pocket.anchor.startRowId === anchor.startRowId && pocket.anchor.endRowId === anchor.endRowId)),
    );
    if (existing) {
      pocketStore.openPocket(existing.id);
      window.getSelection()?.removeAllRanges();
      setSelection(null);
      return;
    }
    const file = reviewStore.selectedFile();
    const id = pocketStore.createPocket({
      sourceId: reviewStore.source.id,
      sourceLabel: reviewStore.source.label,
      repositoryPath: reviewStore.repositoryPath() ?? "",
      filePath: file.path,
      scope,
      anchor,
      question: value ? "Explain these selected changes." : "Explain this file diff.",
      context,
    });
    void explainPocket(id);
    window.getSelection()?.removeAllRanges();
    setSelection(null);
  }

  function buildDiffContext(value: RowSelection | null): string {
    const limit = settingsStore.settings().aiContextLines;
    const neighbors = Math.floor(limit / 2);
    const start = value ? Math.max(0, value.startIndex - neighbors) : 0;
    const end = value ? Math.min(rows().length - 1, value.endIndex + neighbors) : Math.min(rows().length - 1, limit - 1);
    return rows().slice(start, end + 1).map((row, offset) => {
      const index = start + offset;
      const marker = value && index >= value.startIndex && index <= value.endIndex ? ">" : " ";
      const kind = row.kind === "addition" ? "+" : row.kind === "deletion" ? "-" : " ";
      return `${marker} ${row.oldLine ?? ""}\t${row.newLine ?? ""}\t${kind}${row.content}`;
    }).join("\n");
  }

  return (
    <div class={`diff-viewport highlight-${settingsStore.settings().diffHighlightMode} file-${fileStatus()}`} ref={setScrollElement} onMouseUp={selectNativeRows}>
      <div class="virtual-diff" style={{ height: `${virtualizer.getTotalSize()}px`, "min-width": `${contentWidth()}px` }}>
        <For each={virtualizer.getVirtualItems()}>
          {(virtualRow) => {
            const item = () => renderItems()[virtualRow.index];
            return (
              <Show when={item()}>
                {(current) => {
                  const value = current();
                  return (
                    <div
                      class="virtual-row"
                      style={{ transform: `translateY(${virtualRow.start}px)` }}
                      data-index={virtualRow.index}
                      ref={(element) => virtualizer.measureElement(element)}
                    >
                      <DiffRow
                        left={value.left}
                        right={value.right}
                        mode={reviewStore.diffMode()}
                        pockets={pocketStore.pockets().filter((pocket) =>
                          pocket.sourceId === reviewStore.source.id
                          && pocket.anchor.fileId === reviewStore.selectedFileId()
                          && (pocket.scope ?? "selection") === "selection"
                          && (value.left ? pocket.anchor.endRowId === value.left.id : false || (value.right ? pocket.anchor.endRowId === value.right.id : false)),
                        )}
                        oldTokens={value.left?.oldLine ? syntaxStore.oldLines()[value.left.oldLine - 1] : undefined}
                        newTokens={newLineTokens(value.left, value.right, syntaxStore)}
                        selected={(value.left ? selectedIds().has(value.left.id) : false) || (value.right ? selectedIds().has(value.right.id) : false)}
                        leftChanged={value.left ? (intralineRanges().get(value.left.id) ?? []) : []}
                        rightChanged={value.right ? (intralineRanges().get(value.right.id) ?? []) : []}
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
      <div class="keyboard-hints"><kbd>J/K</kbd> files <kbd>E</kbd> explain file/selection <kbd>V</kbd> viewed</div>
    </div>
  );
};

function elementFromNode(node: Node | null): Element | null {
  if (!node) return null;
  return node.nodeType === Node.ELEMENT_NODE ? node as Element : node.parentElement;
}

function newLineTokens(left: DiffRowModelReview | null, right: DiffRowModelReview | null, syntax: typeof syntaxStore) {
  const newLine = right?.newLine ?? left?.newLine;
  return newLine ? syntax.newLines()[newLine - 1] : undefined;
}
