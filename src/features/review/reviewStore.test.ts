import { afterEach, describe, expect, it } from "vitest";
import type { ChangedFile, ReviewSource } from "../../domain/review";
import { emptySource } from "../../domain/reviewSources";
import { reviewStore } from "./reviewStore";

const source: ReviewSource = {
  id: "working-tree:test",
  kind: "working-tree",
  label: "Working tree · test",
  description: "test",
  filesChanged: 2,
  additions: 2,
  deletions: 0,
};

const file = (id: string): ChangedFile => ({ id, path: `${id}.ts`, additions: 1, deletions: 0, viewed: false, status: "modified" });

describe("reviewStore live refresh", () => {
  afterEach(() => reviewStore.loadReview(emptySource, [], [], ""));

  it("preserves selected and viewed files while replacing live data", () => {
    reviewStore.loadReview(source, [file("a"), file("b")], [], "C:/repo");
    reviewStore.setSelectedFileId("b");
    reviewStore.toggleViewed("b");

    reviewStore.refreshReview(source, [file("b"), file("c")], [], "C:/repo");

    expect(reviewStore.selectedFileId()).toBe("b");
    expect(reviewStore.viewedFiles().has("b")).toBe(true);
    expect(reviewStore.files.map((item) => item.id)).toEqual(["b", "c"]);
  });

  it("revisions every row document replacement", () => {
    const before = reviewStore.rowsRevision();
    reviewStore.setRows([]);
    expect(reviewStore.rowsRevision()).toBe(before + 1);
    reviewStore.refreshReview(source, [file("a")], [], "C:/repo");
    expect(reviewStore.rowsRevision()).toBe(before + 2);
  });
});
