import { describe, expect, it } from "vitest";
import type { ChangedFile } from "../domain/review";
import { buildFileGroups } from "./fileGrouping";

function file(path: string, additions = 1, deletions = 0): ChangedFile {
  return { id: path, path, additions, deletions, viewed: false, status: "modified" };
}

describe("buildFileGroups", () => {
  it("returns a root group for flat files", () => {
    const groups = buildFileGroups(["a.ts", "b.ts"], [file("a.ts"), file("b.ts", 2, 1)]);
    expect(groups).toHaveLength(1);
    expect(groups[0].name).toBe("(root)");
    expect(groups[0].files.map((entry) => entry.path)).toEqual(["a.ts", "b.ts"]);
    expect(groups[0].stats).toEqual({ files: 2, additions: 3, deletions: 1 });
  });

  it("groups nested workspace paths and rolls up stats", () => {
    const files = [
      file("crates/api/src/lib.rs", 10),
      file("crates/core/src/lib.rs", 4, 2),
      file("README.md", 1),
    ];
    const groups = buildFileGroups(files.map((entry) => entry.path), files);
    expect(groups.map((group) => group.name)).toEqual(["(root)", "crates"]);
    const crates = groups[1];
    expect(crates.path).toBe("crates");
    expect(cratsChildren(crates)).toEqual(["api/src", "core/src"]);
    expect(crates.stats).toEqual({ files: 2, additions: 14, deletions: 2 });
  });

  it("collapses single-chain directories into one node", () => {
    const files = [file("web/ui/components/Button.tsx")];
    const groups = buildFileGroups([files[0].path], files);
    expect(groups).toHaveLength(1);
    expect(groups[0].name).toBe("web/ui/components");
    expect(groups[0].files[0].path).toBe("web/ui/components/Button.tsx");
  });

  it("keeps folder node when folder also has direct files", () => {
    const files = [file("src/main.ts"), file("src/lib/util.ts")];
    const groups = buildFileGroups(["src/main.ts", "src/lib/util.ts"], files);
    expect(groups).toHaveLength(1);
    expect(groups[0].name).toBe("src");
    expect(groups[0].children.map((child) => child.name)).toEqual(["lib"]);
    expect(groups[0].files.map((entry) => entry.path)).toEqual(["src/main.ts"]);
  });

  it("sorts groups and files by name", () => {
    const files = [file("zeta/one.ts"), file("alpha/two.ts")];
    const groups = buildFileGroups(["zeta/one.ts", "alpha/two.ts"], files);
    expect(groups.map((group) => group.name)).toEqual(["alpha", "zeta"]);
  });

  it("handles backslash separators", () => {
    const files = [file("crates\\api\\src\\lib.rs")];
    const groups = buildFileGroups([files[0].path], files);
    expect(groups[0].name).toBe("crates/api/src");
  });
});

function cratsChildren(node: { children: Array<{ name: string }> }): string[] {
  return node.children.map((child) => child.name);
}
