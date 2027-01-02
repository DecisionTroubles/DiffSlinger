import { describe, expect, it } from "vitest";
import type { InlineCallSite } from "../features/explore/exploreTypes";
import { linkLineTokens } from "./codeLineLinks";

const sampleCall: InlineCallSite = {
  line: 10,
  startByte: 50,
  targetLabel: "indexProject",
  targetSymbolId: 42,
  targetName: "index_project",
  targetQualifiedName: "index_project",
  targetPath: "src-tauri/src/commands/index.rs",
  targetLayer: "IPC Command",
  targetKind: "command",
  edgeKind: "crosses-boundary",
};

describe("linkLineTokens", () => {
  it("links exact call identifiers inside syntax tokens without partial word matches", () => {
    const segs = linkLineTokens(
      "  const stats = await api.indexProject(summary.id);",
      [
        { content: "  const stats = await api.", color: "#ccc" },
        { content: "indexProject", color: "#7c86de" },
        { content: "(summary.id);", color: "#ccc" },
      ],
      [sampleCall],
    );

    const linked = segs.filter((s) => s.call);
    expect(linked).toHaveLength(1);
    expect(linked[0].text).toBe("indexProject");
    expect(linked[0].call?.targetSymbolId).toBe(42);
  });

  it("ignores substring matches inside longer identifiers", () => {
    const segs = linkLineTokens(
      "const myindexProjectHelper = 1;",
      undefined,
      [sampleCall],
    );
    expect(segs.some((s) => s.call)).toBe(false);
  });
});
