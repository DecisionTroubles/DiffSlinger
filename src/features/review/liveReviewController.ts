import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { watchRepository } from "../../services/repository";
import { syncArchitecturePaths } from "../explore/architectureStore";
import { projectStore } from "../project/projectStore";
import { refreshWorkingTree } from "./repositoryController";
import { reviewStore } from "./reviewStore";

interface RepositoryChangedPayload {
  repositoryPath: string;
  paths: string[] | null;
}

let listener: Promise<UnlistenFn> | undefined;
let active: ReturnType<typeof createWatchSession> | undefined;

function createWatchSession(path: string) {
  let refreshTimer: number | undefined;
  let indexTimer: number | undefined;
  let refreshPaths: Set<string> | null = new Set();
  let indexPaths: Set<string> | null = new Set();

  const current = (): boolean => active === session && projectStore.projectPath() === path;

  function refreshDiff() {
    if (!current() || reviewStore.sourceKind() !== "working-tree") return;
    if (reviewStore.loading()) {
      refreshTimer = window.setTimeout(refreshDiff, 120);
      return;
    }
    const changed = refreshPaths;
    refreshPaths = new Set();
    void refreshWorkingTree(false, changed);
  }

  function refreshIndex() {
    if (!current()) return;
    const changed = indexPaths;
    indexPaths = new Set();
    void syncArchitecturePaths(changed ? [...changed] : null);
  }

  const session = {
    path,
    current,
    changed(paths: string[] | null) {
      if (paths === null) {
        refreshPaths = null;
        indexPaths = null;
      } else {
        for (const name of paths) {
          refreshPaths?.add(name);
          indexPaths?.add(name);
        }
      }
      window.clearTimeout(refreshTimer);
      refreshTimer = window.setTimeout(refreshDiff, 120);
      window.clearTimeout(indexTimer);
      indexTimer = window.setTimeout(refreshIndex, 450);
    },
    stop() {
      window.clearTimeout(refreshTimer);
      window.clearTimeout(indexTimer);
    },
  };
  return session;
}

export async function trackRepository(path: string): Promise<void> {
  if (!("__TAURI_INTERNALS__" in window) || active?.path === path) return;
  active?.stop();
  const session = createWatchSession(path);
  active = session;
  try {
    listener ??= listen<RepositoryChangedPayload>("repository-changed", ({ payload }) => {
      if (active?.path === payload.repositoryPath) active.changed(payload.paths);
    }).catch((error) => {
      listener = undefined;
      throw error;
    });
    await listener;
    if (!session.current()) return;
    await watchRepository(path);
  } catch (error) {
    if (session.current()) {
      session.stop();
      active = undefined;
      throw error;
    }
  }
}
