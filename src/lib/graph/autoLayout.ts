export interface LayoutBox {
  id: number;
  x: number;
  y: number;
  width: number;
  height: number;
  pinned?: boolean;
}

export interface SimpleEdge {
  from: number;
  to: number;
}

export const DEFAULT_BUBBLE_WIDTH = 310;
export const DEFAULT_BUBBLE_HEIGHT = 210;
const COLUMN_GAP = 110;
const ROW_GAP = 32;

export function placeRelativeBubble(
  anchor: LayoutBox,
  direction: "outgoing" | "incoming",
  existing: readonly LayoutBox[],
  width = DEFAULT_BUBBLE_WIDTH,
  height = DEFAULT_BUBBLE_HEIGHT,
): { x: number; y: number } {
  const baseX = direction === "outgoing"
    ? anchor.x + anchor.width + COLUMN_GAP
    : anchor.x - width - COLUMN_GAP;
  let candidateY = anchor.y;

  for (let step = 0; step < 30; step += 1) {
    const candidate = { x: baseX, y: candidateY, width, height };
    if (!overlapsAny(candidate, existing)) {
      return { x: Math.round(baseX), y: Math.round(candidateY) };
    }
    candidateY = step % 2 === 0
      ? anchor.y + Math.ceil((step + 1) / 2) * (height + ROW_GAP)
      : anchor.y - Math.ceil((step + 1) / 2) * (height + ROW_GAP);
  }
  return { x: Math.round(baseX), y: Math.round(candidateY) };
}

export function tidyGraphLayout(
  boxes: readonly LayoutBox[],
  edges: readonly SimpleEdge[],
  rootId?: number,
): Map<number, { x: number; y: number }> {
  const result = new Map<number, { x: number; y: number }>();
  if (boxes.length === 0) return result;

  const ids = new Set(boxes.map((b) => b.id));
  const outgoing = new Map<number, number[]>();
  const incomingCount = new Map<number, number>();
  for (const box of boxes) {
    outgoing.set(box.id, []);
    incomingCount.set(box.id, 0);
  }
  for (const edge of edges) {
    if (edge.from === edge.to || !ids.has(edge.from) || !ids.has(edge.to)) continue;
    outgoing.get(edge.from)?.push(edge.to);
    incomingCount.set(edge.to, (incomingCount.get(edge.to) ?? 0) + 1);
  }

  const ranks = new Map<number, number>();
  const queue: number[] = [];
  if (rootId !== undefined && ids.has(rootId)) {
    ranks.set(rootId, 0);
    queue.push(rootId);
  }
  for (const box of boxes) {
    if (!ranks.has(box.id) && (incomingCount.get(box.id) ?? 0) === 0) {
      ranks.set(box.id, 0);
      queue.push(box.id);
    }
  }
  for (const box of boxes) {
    if (!ranks.has(box.id)) {
      ranks.set(box.id, 0);
      queue.push(box.id);
    }
  }

  let cursor = 0;
  while (cursor < queue.length) {
    const current = queue[cursor++];
    const currentRank = ranks.get(current) ?? 0;
    for (const next of outgoing.get(current) ?? []) {
      const targetRank = Math.min(currentRank + 1, boxes.length);
      if ((ranks.get(next) ?? -1) < targetRank && targetRank <= 12) {
        ranks.set(next, targetRank);
        queue.push(next);
      }
    }
  }

  const columns = new Map<number, LayoutBox[]>();
  for (const box of boxes) {
    if (box.pinned) {
      result.set(box.id, { x: box.x, y: box.y });
      continue;
    }
    const col = ranks.get(box.id) ?? 0;
    const list = columns.get(col) ?? [];
    list.push(box);
    columns.set(col, list);
  }

  const sortedCols = [...columns.keys()].sort((a, b) => a - b);
  let x = 48;
  for (const col of sortedCols) {
    const items = columns.get(col) ?? [];
    items.sort((a, b) => a.y - b.y || a.id - b.id);
    let y = 48;
    let maxWidth = DEFAULT_BUBBLE_WIDTH;
    for (const item of items) {
      result.set(item.id, { x: Math.round(x), y: Math.round(y) });
      y += item.height + ROW_GAP;
      if (item.width > maxWidth) maxWidth = item.width;
    }
    x += maxWidth + COLUMN_GAP;
  }
  return result;
}

function overlapsAny(
  candidate: { x: number; y: number; width: number; height: number },
  existing: readonly LayoutBox[],
): boolean {
  const pad = 18;
  return existing.some((box) =>
    candidate.x < box.x + box.width + pad
    && candidate.x + candidate.width + pad > box.x
    && candidate.y < box.y + box.height + pad
    && candidate.y + candidate.height + pad > box.y,
  );
}
