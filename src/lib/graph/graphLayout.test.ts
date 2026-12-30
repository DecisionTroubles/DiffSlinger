import { describe, expect, it } from "vitest";
import { placeRelativeBubble, tidyGraphLayout } from "./autoLayout";
import { computeLaneLayout, inferLayer } from "./laneLayout";
import { computeZoneCurve, layoutLandscapeZones } from "./landscapeLayout";
import { computeWirePath } from "./wirePaths";

describe("graph layout and wire math", () => {
  it("places outgoing and incoming bubbles without overlapping existing cards", () => {
    const root = { id: 1, x: 40, y: 100, width: 300, height: 180 };
    const first = placeRelativeBubble(root, "outgoing", [root], 300, 180);
    expect(first.x).toBeGreaterThan(root.x + root.width);
    expect(first.y).toBe(100);

    const occupied = [root, { id: 2, x: first.x, y: first.y, width: 300, height: 180 }];
    const second = placeRelativeBubble(root, "outgoing", occupied, 300, 180);
    expect(second.x).toBe(first.x);
    expect(second.y).not.toBe(first.y);
  });

  it("ranks connected bubbles left-to-right while preserving pinned coordinates", () => {
    const boxes = [
      { id: 1, x: 0, y: 0, width: 300, height: 160 },
      { id: 2, x: 0, y: 0, width: 300, height: 160 },
      { id: 3, x: 999, y: 555, width: 300, height: 160, pinned: true },
    ];
    const laid = tidyGraphLayout(boxes, [{ from: 1, to: 2 }], 1);
    expect((laid.get(2)?.x ?? 0)).toBeGreaterThan(laid.get(1)?.x ?? 0);
    expect(laid.get(3)).toEqual({ x: 999, y: 555 });
  });

  it("groups nodes into ordered architectural swimlanes", () => {
    expect(inferLayer("src/pages/ExplorePage.tsx", "component")).toBe("ui");
    expect(inferLayer("src/features/review/repositoryController.ts", "function")).toBe("features");
    expect(inferLayer("src/services/repository.ts", "function")).toBe("ipc");
    expect(inferLayer("src-tauri/src/commands/index.rs", "command")).toBe("rust-commands");
    expect(inferLayer("src-tauri/src/services/git.rs", "method")).toBe("rust-services");

    const result = computeLaneLayout([
      { id: 1, x: 0, y: 0, width: 300, height: 160, relPath: "src/pages/App.tsx", symbolKind: "component" },
      { id: 2, x: 0, y: 0, width: 300, height: 160, relPath: "src-tauri/src/commands/index.rs", symbolKind: "command" },
    ]);
    expect(result.lanes.map((lane) => lane.key)).toEqual(["ui", "rust-commands"]);
    expect((result.positions.get(2)?.x ?? 0)).toBeGreaterThan(result.positions.get(1)?.x ?? 0);
  });

  it("computes forward and backward Bezier wires", () => {
    const forward = computeWirePath({ x: 300, y: 120 }, { x: 460, y: 180 });
    expect(forward.backward).toBe(false);
    expect(forward.path.startsWith("M 300 120 C")).toBe(true);

    const backward = computeWirePath({ x: 500, y: 120 }, { x: 200, y: 140 });
    expect(backward.backward).toBe(true);
    expect(backward.midY).toBeLessThan(120);
  });

  it("lays out landscape zones and bundled quadratic curves", () => {
    const { rects, height } = layoutLandscapeZones([
      { path: "src/pages", symbolCount: 20, fileCount: 4 },
      { path: "src-tauri/src/services", symbolCount: 60, fileCount: 12 },
    ], 900);
    expect(rects).toHaveLength(2);
    expect(height).toBeGreaterThan(100);
    const curve = computeZoneCurve(rects[0], rects[1]);
    expect(curve.path).toContain(" Q ");
  });
});
