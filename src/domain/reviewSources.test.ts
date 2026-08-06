import { describe, expect, it } from "vitest";
import { cycleSourceKind } from "./reviewSources";

describe("source cycling", () => {
  it("cycles forward and wraps backward", () => {
    expect(cycleSourceKind("agent-step", 1)).toBe("commit");
    expect(cycleSourceKind("agent-step", -1)).toBe("working-tree");
  });
});
