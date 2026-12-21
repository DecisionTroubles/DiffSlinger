import { describe, expect, it } from "vitest";
import { parseUnifiedDiff } from "./parseUnifiedDiff";

describe("parseUnifiedDiff", () => {
  it("keeps header-like source lines, Unicode and CRLF line numbers", () => {
    const rows = parseUnifiedDiff("--- a/文.md\r\n+++ b/文.md\r\n@@ -1,2 +1,2 @@\r\n---old\r\n+++新\r\n same\r\n");
    expect(rows.slice(1).map(row => [row.content, row.oldLine, row.newLine])).toEqual([
      ["--old", 1, null], ["++新", null, 1], ["same", 2, 2],
    ]);
  });

  it("shows binary and mode-only patches without inventing line numbers", () => {
    for (const patch of ["Binary files a/image and b/image differ", "old mode 100644\nnew mode 100755"]) {
      const rows = parseUnifiedDiff(patch);
      expect(rows.map(row => row.content)).toEqual(patch.split("\n"));
      expect(rows.every(row => row.kind === "metadata" && row.oldLine === null && row.newLine === null)).toBe(true);
    }
  });
  it("tracks old and new line numbers across row kinds", () => {
    const rows = parseUnifiedDiff("--- a/a.ts\n+++ b/a.ts\n@@ -2,2 +2,3 @@\n keep\n-old\n+new\n+extra\n\\ No newline at end of file\n");

    expect(rows.map((row) => [row.kind, row.oldLine, row.newLine])).toEqual([
      ["hunk", null, null],
      ["context", 2, 2],
      ["deletion", 3, null],
      ["addition", null, 3],
      ["addition", null, 4],
    ]);
  });
});
