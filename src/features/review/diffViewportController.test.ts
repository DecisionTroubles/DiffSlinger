import { describe, expect, it, vi } from "vitest";
import { createDiffViewportController, diffRowHeight, type DiffViewportAdapter } from "./diffViewportController";

function harness(visibleChange = false) {
  const frames: Array<() => void> = [];
  const adapter: DiffViewportAdapter = {
    resetOrigin: vi.fn(),
    resetMeasurements: vi.fn(),
    hasVisibleChange: vi.fn(() => visibleChange),
    scrollToIndex: vi.fn(),
  };
  const controller = createDiffViewportController(
    (callback) => { frames.push(callback); return frames.length; },
    vi.fn(),
  );
  const flush = () => { while (frames.length) frames.shift()?.(); };
  return { adapter, controller, flush };
}

describe("diff viewport controller", () => {
  it("uses the configured CSS line-height formula", () => {
    expect(diffRowHeight(12)).toBe(25);
    expect(diffRowHeight(20)).toBe(33);
  });

  it("resets a newly opened document before measuring and positioning it", () => {
    const { adapter, controller, flush } = harness();
    controller.sync({ documentKey: "source:file-a", revision: 1, rowCount: 100, targetIndex: 40, alignment: "center" }, adapter);
    expect(adapter.resetOrigin).toHaveBeenCalledOnce();
    expect(adapter.scrollToIndex).not.toHaveBeenCalled();

    flush();

    expect(adapter.resetMeasurements).toHaveBeenCalledOnce();
    expect(adapter.scrollToIndex).toHaveBeenCalledWith(40, "center");
  });

  it("remeasures live refreshes without moving a visible change", () => {
    const { adapter, controller, flush } = harness(true);
    controller.sync({ documentKey: "source:file-a", revision: 1, rowCount: 100, targetIndex: 40, alignment: "center" }, adapter);
    flush();
    vi.mocked(adapter.scrollToIndex).mockClear();

    controller.sync({ documentKey: "source:file-a", revision: 2, rowCount: 101, targetIndex: 40, alignment: "center" }, adapter);
    flush();

    expect(adapter.resetOrigin).toHaveBeenCalledOnce();
    expect(adapter.resetMeasurements).toHaveBeenCalledTimes(2);
    expect(adapter.scrollToIndex).not.toHaveBeenCalled();
  });

  it("positions each document revision only once", () => {
    const { adapter, controller, flush } = harness();
    const request = { documentKey: "source:file-a", revision: 3, rowCount: 10, targetIndex: 0, alignment: "start" as const };
    controller.sync(request, adapter);
    flush();
    controller.sync(request, adapter);
    flush();
    expect(adapter.scrollToIndex).toHaveBeenCalledOnce();
  });
});
