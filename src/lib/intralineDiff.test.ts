import { describe, expect, it } from "vitest";
import type { DiffRow } from "../domain/review";
import { buildIntralineRanges } from "./intralineDiff";

describe("buildIntralineRanges", () => {
  it("isolates single-character and separate edits in paired lines", () => {
    const rows = [
      row("old", "deletion", "const color = 'reed';"),
      row("new", "addition", "const colour = 'red';"),
    ];

    const ranges = buildIntralineRanges(rows);
    expect(ranges.get("old")?.map((range) => rows[0].content.slice(range.start, range.end))).toEqual(["e"]);
    expect(ranges.get("new")?.map((range) => rows[1].content.slice(range.start, range.end))).toEqual(["u"]);
  });

  it("marks the visible text of an unpaired added line", () => {
    const rows = [row("new", "addition", "  added value  ")];
    expect(buildIntralineRanges(rows).get("new")).toEqual([{ start: 2, end: 13 }]);
  });
});

function row(id: string, kind: DiffRow["kind"], content: string): DiffRow {
  return { id, kind, content, oldLine: null, newLine: null, hunkId: "hunk-0" };
}
