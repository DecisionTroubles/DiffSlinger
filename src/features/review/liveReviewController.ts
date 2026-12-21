import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { captureRepositoryStep, startRepositoryTracking, watchRepository } from "../../services/repository";
import { refreshWorkingTree, selectStep } from "./repositoryController";
import { reviewStore } from "./reviewStore";

interface RepositoryChangedPayload {
  repositoryPath: string;
  paths: string[] | null;
}

let listener: Promise<UnlistenFn> | undefined;
let active: ReturnType<typeof createTrackingSession> | undefined;

function createTrackingSession(path: string) {
  let refreshTimer: number | undefined;
  let captureTimer: number | undefined;
  let dirtyPaths: Set<string> | null = new Set();
  let refreshPaths: Set<string> | null = new Set();
  let ready = false;
  let captureRunning = false;
  let pending = false;

  const current = (): boolean => active === session && reviewStore.repositoryPath() === path;

  function refresh() {
    if (!current() || reviewStore.sourceKind() !== "working-tree") return;
    if (reviewStore.loading()) refreshTimer = window.setTimeout(refresh, 120);
    else {
      const changed = refreshPaths;
      refreshPaths = new Set();
      void refreshWorkingTree(false, changed);
    }
  }

  async function capture() {
    if (!current() || !ready || captureRunning || !pending) return;
    captureRunning = true;
    pending = false;
    const paths = dirtyPaths;
    dirtyPaths = new Set();
    try {
      const step = await captureRepositoryStep(path, paths && [...paths]);
      if (!current() || !step) return;
      const selected = reviewStore.selectedStepId();
      const follow = !selected || selected === reviewStore.steps.at(-1)?.id;
      reviewStore.addStep(step);
      if (follow && !reviewStore.loading() && reviewStore.sourceKind() === "agent-step") await selectStep(step.id);
    } catch (error) {
      if (current()) {
        dirtyPaths = null; // Reconcile the whole tree on the next event after a failed capture.
        reviewStore.setError(error instanceof Error ? error.message : String(error));
      }
    } finally {
      captureRunning = false;
      if (current() && pending) scheduleCapture();
    }
  }

  function scheduleCapture() {
    window.clearTimeout(captureTimer);
    captureTimer = window.setTimeout(() => void capture(), 1800);
  }

  const session = {
    path,
    current,
    changed(paths: string[] | null) {
      if (paths === null) {
        dirtyPaths = null;
        refreshPaths = null;
      } else {
        for (const name of paths) {
          dirtyPaths?.add(name);
          refreshPaths?.add(name);
        }
      }
      pending = true;
      window.clearTimeout(refreshTimer);
      refreshTimer = window.setTimeout(refresh, 120);
      scheduleCapture();
    },
    started() {
      ready = true;
      if (pending) scheduleCapture();
    },
    stop() {
      window.clearTimeout(refreshTimer);
      window.clearTimeout(captureTimer);
    },
  };
  return session;
}

export async function trackRepository(path: string): Promise<void> {
  if (!("__TAURI_INTERNALS__" in window) || active?.path === path) return;
  active?.stop();
  const session = createTrackingSession(path);
  active = session;
  try {
    listener ??= listen<RepositoryChangedPayload>("repository-changed", ({ payload }) => {
      if (active?.path === payload.repositoryPath) active.changed(payload.paths);
    }).catch(error => { listener = undefined; throw error; });
    await listener;
    if (!session.current()) return;
    await watchRepository(path);
    if (!session.current()) return;
    const steps = await startRepositoryTracking(path);
    if (!session.current()) return;
    reviewStore.setSteps(steps);
    session.started();
    if (!reviewStore.loading() && reviewStore.sourceKind() === "agent-step" && steps.length) {
      await selectStep(steps[steps.length - 1].id);
    }
  } catch (error) {
    if (session.current()) {
      session.stop();
      active = undefined;
      throw error;
    }
  }
}
