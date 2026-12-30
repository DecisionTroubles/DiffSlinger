import { describe, expect, it } from "vitest";
import { cycleSourceKind } from "./reviewSources";

describe("source cycling", () => {
  it("cycles forward and wraps backward", () => {
    expect(cycleSourceKind("commit", 1)).toBe("working-tree");
    expect(cycleSourceKind("commit", -1)).toBe("working-tree");
    expect(cycleSourceKind("working-tree", 1)).toBe("commit");
  });
});
