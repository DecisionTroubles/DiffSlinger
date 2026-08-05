import { describe, expect, it } from "vitest";
import { highlightPair } from "./shikiEngine";

describe("Shiki engine", () => {
  it("returns colored TypeScript tokens", async () => {
    const result = await highlightPair("typescript", "", "const answer: number = 42;");

    expect(result.newLines).toHaveLength(1);
    expect(result.newLines[0].map((token) => token.content).join("")).toBe("const answer: number = 42;");
    expect(result.newLines[0].some((token) => token.color)).toBe(true);
  });
});
