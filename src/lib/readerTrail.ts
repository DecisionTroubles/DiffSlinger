import type { InlineCallSite, RibbonCard, TrailNode } from "../features/explore/exploreTypes";

export function insertRibbonCard(
  cards: readonly RibbonCard[],
  card: RibbonCard,
  anchor?: { afterCardId?: string; beforeCardId?: string },
): { cards: RibbonCard[]; activeId: string } {
  const existing = cards.find((c) => c.symbolId === card.symbolId);
  if (existing) {
    const updated = cards.map((c) =>
      c.id === existing.id
        ? { ...c, data: card.data, edgeKind: card.edgeKind ?? c.edgeKind }
        : c,
    );
    return { cards: updated, activeId: existing.id };
  }

  const next = [...cards];
  if (anchor?.beforeCardId) {
    const idx = next.findIndex((c) => c.id === anchor.beforeCardId);
    if (idx >= 0) {
      next.splice(idx, 0, card);
      return { cards: next, activeId: card.id };
    }
  }
  if (anchor?.afterCardId) {
    const idx = next.findIndex((c) => c.id === anchor.afterCardId);
    if (idx >= 0) {
      next.splice(idx + 1, 0, card);
      return { cards: next, activeId: card.id };
    }
  }
  next.push(card);
  return { cards: next, activeId: card.id };
}

export function recordTrailVisit(
  nodes: readonly TrailNode[],
  visit: Omit<TrailNode, "id">,
  nextId: () => string,
): { nodes: TrailNode[]; activeId: string } {
  const duplicate = nodes.find(
    (n) => n.parentId === visit.parentId && n.symbolId === visit.symbolId,
  );
  if (duplicate) {
    return { nodes: [...nodes], activeId: duplicate.id };
  }
  const created: TrailNode = { ...visit, id: nextId() };
  return { nodes: [...nodes, created], activeId: created.id };
}

export function groupInlineCallsByLine(
  calls: readonly InlineCallSite[],
): Map<number, InlineCallSite[]> {
  const byLine = new Map<number, InlineCallSite[]>();
  for (const call of calls) {
    const list = byLine.get(call.line);
    if (list) {
      list.push(call);
    } else {
      byLine.set(call.line, [call]);
    }
  }
  return byLine;
}

export function splitPathBreadcrumbs(prefix: string): { label: string; prefix: string }[] {
  const clean = prefix.replace(/^\/+|\/+$/g, "");
  const crumbs = [{ label: "root", prefix: "" }];
  if (!clean) return crumbs;
  const parts = clean.split("/");
  let acc = "";
  for (const part of parts) {
    acc = acc ? `${acc}/${part}` : part;
    crumbs.push({ label: part, prefix: acc });
  }
  return crumbs;
}
