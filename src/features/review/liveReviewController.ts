import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
  captureRepositoryStep,
  startRepositoryTracking,
  watchRepository,
} from "../../services/repository";
import { refreshWorkingTree, selectStep } from "./repositoryController";
import { reviewStore } from "./reviewStore";

interface RepositoryChangedPayload {
  repositoryPath: string;
}

let listener: Promise<UnlistenFn> | null = null;
let refreshTimer: number | undefined;
let captureTimer: number | undefined;
let activeRepository = "";

export async function trackRepository(repositoryPath: string): Promise<void> {
  if (!("__TAURI_INTERNALS__" in window) || samePath(activeRepository, repositoryPath)) return;
  window.clearTimeout(refreshTimer);
  window.clearTimeout(captureTimer);
  listener ??= listen<RepositoryChangedPayload>("repository-changed", ({ payload }) => {
    if (!samePath(payload.repositoryPath, activeRepository)) return;
    window.clearTimeout(refreshTimer);
    refreshTimer = window.setTimeout(() => void refreshWorkingTree(), 120);
    window.clearTimeout(captureTimer);
    captureTimer = window.setTimeout(() => void captureStableStep(), 1800);
  });
  await listener;
  const steps = await startRepositoryTracking(repositoryPath);
  await watchRepository(repositoryPath);
  activeRepository = repositoryPath;
  reviewStore.setSteps(steps);
  reviewStore.setSelectedStepId("");
}

async function captureStableStep() {
  const repositoryPath = reviewStore.repositoryPath();
  if (!repositoryPath || !samePath(repositoryPath, activeRepository)) return;
  try {
    const previousLatest = reviewStore.steps.at(-1)?.id ?? "";
    const followingLatest = !reviewStore.selectedStepId() || reviewStore.selectedStepId() === previousLatest;
    const step = await captureRepositoryStep(repositoryPath);
    if (!step) return;
    reviewStore.addStep(step);
    if (reviewStore.sourceKind() === "agent-step" && followingLatest) await selectStep(step.id);
  } catch (error) {
    reviewStore.setError(error instanceof Error ? error.message : String(error));
  }
}

function samePath(left: string, right: string) {
  return left.replace(/[\\/]$/, "").toLowerCase() === right.replace(/[\\/]$/, "").toLowerCase();
}
