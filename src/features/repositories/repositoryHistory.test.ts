import { describe, expect, it } from "vitest";
import { normalizeRecentRepositories } from "./repositoryHistory";

describe("normalizeRecentRepositories", () => {
  it("keeps valid projects newest-first and drops malformed storage entries", () => {
    expect(normalizeRecentRepositories([
      { path: "C:\\Projects\\older", name: "older", lastOpenedAt: 1 },
      { path: "", name: "invalid", lastOpenedAt: 3 },
      { path: "C:\\Projects\\newer", name: "newer", lastOpenedAt: 2 },
    ])).toEqual([
      { path: "C:\\Projects\\newer", name: "newer", lastOpenedAt: 2 },
      { path: "C:\\Projects\\older", name: "older", lastOpenedAt: 1 },
    ]);
  });
});
