import { describe, expect, it } from "vitest";
import type { InlineCallSite, RibbonCard, SymbolReaderData, TrailNode } from "../features/explore/exploreTypes";
import {
  groupInlineCallsByLine,
  insertRibbonCard,
  recordTrailVisit,
  splitPathBreadcrumbs,
} from "./readerTrail";

function fakeCard(id: string, symbolId: number): RibbonCard {
  const data: SymbolReaderData = {
    symbol: {
      symbolId,
      fileId: 1,
      name: `fn${symbolId}`,
      qualifiedName: `fn${symbolId}`,
      kind: "function",
      relPath: "src/app.ts",
      startLine: 1,
      endLine: 10,
      layer: "Domain",
      edgeKind: null,
      incomingCount: 0,
      outgoingCount: 0,
    },
    signature: `function fn${symbolId}()`,
    inlineCalls: [],
    skeleton: [],
    signalLines: [1],
    callers: [],
    callees: [],
    sinks: [],
    understood: false,
    note: "",
    details: {
      docComment: null,
      summary: "function (10 lines)",
      isAsync: false,
      isFallible: false,
      isExported: true,
      lineCount: 10,
      guardCount: 0,
      branchCount: 0,
      params: [],
      returnType: null,
      referencedTypes: [],
      steps: [],
    },
  };
  return { id, symbolId, data, density: "signal", pinned: false, edgeKind: null };
}

describe("readerTrail helpers", () => {
  it("inserts cards after/before anchors and focuses existing cards without duplicating", () => {
    const c1 = fakeCard("c1", 1);
    const c2 = fakeCard("c2", 2);
    const c3 = fakeCard("c3", 3);
    const c0 = fakeCard("c0", 0);

    const r1 = insertRibbonCard([c1, c3], c2, { afterCardId: "c1" });
    expect(r1.cards.map((c) => c.symbolId)).toEqual([1, 2, 3]);
    expect(r1.activeId).toBe("c2");

    const r2 = insertRibbonCard(r1.cards, c0, { beforeCardId: "c1" });
    expect(r2.cards.map((c) => c.symbolId)).toEqual([0, 1, 2, 3]);

    const dup = insertRibbonCard(r2.cards, fakeCard("c2-dup", 2));
    expect(dup.cards.length).toBe(4);
    expect(dup.activeId).toBe("c2");
  });

  it("builds a branching trail without duplicating identical sibling visits", () => {
    let seq = 0;
    const nextId = () => `t${++seq}`;
    const base: Omit<TrailNode, "id"> = {
      symbolId: 10,
      name: "App",
      qualifiedName: "App",
      layer: "UI View",
      relPath: "src/App.tsx",
      startLine: 1,
      edgeKind: null,
      parentId: null,
    };
    const r1 = recordTrailVisit([], base, nextId);
    const r2 = recordTrailVisit(r1.nodes, { ...base, symbolId: 20, name: "load", parentId: r1.activeId }, nextId);
    const r3 = recordTrailVisit(r2.nodes, { ...base, symbolId: 20, name: "load", parentId: r1.activeId }, nextId);
    expect(r3.nodes.length).toBe(2);
    expect(r3.activeId).toBe(r2.activeId);
  });

  it("groups inline calls by line number and splits atlas breadcrumbs", () => {
    const sites: InlineCallSite[] = [
      {
        line: 12,
        startByte: 100,
        targetLabel: "a",
        targetSymbolId: 1,
        targetName: "a",
        targetQualifiedName: "a",
        targetPath: "a.ts",
        targetLayer: "Domain",
        targetKind: "function",
        edgeKind: "calls",
      },
      {
        line: 12,
        startByte: 112,
        targetLabel: "b",
        targetSymbolId: 2,
        targetName: "b",
        targetQualifiedName: "b",
        targetPath: "b.ts",
        targetLayer: "Domain",
        targetKind: "function",
        edgeKind: "crosses-boundary",
      },
    ];
    const grouped = groupInlineCallsByLine(sites);
    expect(grouped.get(12)?.length).toBe(2);
    expect(splitPathBreadcrumbs("src/features/explore")).toEqual([
      { label: "root", prefix: "" },
      { label: "src", prefix: "src" },
      { label: "features", prefix: "src/features" },
      { label: "explore", prefix: "src/features/explore" },
    ]);
  });
});
