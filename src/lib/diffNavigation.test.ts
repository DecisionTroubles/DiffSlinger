import { describe, expect, it } from "vitest";
import type { DiffRow } from "../domain/review";
import { initialDiffRowIndex } from "./diffNavigation";

const row = (kind: DiffRow["kind"]): DiffRow => ({
  id: kind,
  kind,
  oldLine: 1,
  newLine: 1,
  content: kind,
  hunkId: "hunk-0",
});

describe("initialDiffRowIndex", () => {
  it("starts new files at top", () => {
    expect(initialDiffRowIndex([row("hunk"), row("addition")], "added")).toBe(0);
  });

  it("targets first actual change in existing files", () => {
    const rows = [row("hunk"), row("context"), row("context"), row("addition")];
    expect(initialDiffRowIndex(rows, "modified")).toBe(3);
    expect(initialDiffRowIndex([row("hunk"), row("deletion")], "deleted")).toBe(1);
  });
});
