import { describe, expect, it } from "vitest";
import { parseUnifiedDiff } from "./parseUnifiedDiff";

describe("parseUnifiedDiff", () => {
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
