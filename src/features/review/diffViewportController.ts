export type DiffScrollAlignment = "start" | "center";

export interface DiffViewportRequest {
  documentKey: string;
  revision: number;
  rowCount: number;
  targetIndex: number;
  alignment: DiffScrollAlignment;
}

export interface DiffViewportAdapter {
  resetOrigin(): void;
  resetMeasurements(): void;
  hasVisibleChange(): boolean;
  scrollToIndex(index: number, alignment: DiffScrollAlignment): void;
}

type FrameScheduler = (callback: () => void) => number;
type FrameCanceller = (frame: number) => void;

export function diffRowHeight(fontSize: number): number {
  return fontSize + 13;
}

export function createDiffViewportController(schedule: FrameScheduler, cancel: FrameCanceller) {
  let positionedDocument = "";
  let positionedRevision = -1;
  let frame: number | undefined;

  function cancelPending() {
    if (frame === undefined) return;
    cancel(frame);
    frame = undefined;
  }

  function sync(request: DiffViewportRequest, adapter: DiffViewportAdapter) {
    if (!request.rowCount) {
      cancelPending();
      if (positionedDocument !== request.documentKey) adapter.resetOrigin();
      return;
    }
    if (positionedDocument === request.documentKey && positionedRevision === request.revision) return;

    const openingDocument = positionedDocument !== request.documentKey;
    positionedDocument = request.documentKey;
    positionedRevision = request.revision;
    cancelPending();
    if (openingDocument) adapter.resetOrigin();

    frame = schedule(() => {
      adapter.resetMeasurements();
      frame = schedule(() => {
        frame = undefined;
        if (!openingDocument && adapter.hasVisibleChange()) return;
        adapter.scrollToIndex(request.targetIndex, request.alignment);
      });
    });
  }

  return { sync, dispose: cancelPending };
}
