import { batch, createSignal } from "solid-js";
import { projectStore } from "../project/projectStore";
import { repositoryHistoryStore } from "../repositories/repositoryHistoryStore";
import * as api from "./exploreApi";
import type {
  FlowStep,
  IndexStats,
  ProjectSummary,
  SymbolBreakdown,
  SystemFlow,
} from "./exploreTypes";
import { clearSnippetCache } from "./snippetCache";

export interface LineRange {
  startLine: number;
  endLine: number;
}

const [project, setProject] = createSignal<ProjectSummary | null>(null);
const [lastStats, setLastStats] = createSignal<IndexStats | null>(null);
const [indexing, setIndexing] = createSignal(false);
const [syncing, setSyncing] = createSignal(false);
const [error, setError] = createSignal<string | null>(null);
const [flows, setFlows] = createSignal<SystemFlow[]>([]);
const [activeFlowTitle, setActiveFlowTitle] = createSignal<string | null>(null);
const [spine, setSpine] = createSignal<FlowStep[]>([]);
const [focusedSymbolId, setFocusedSymbolId] = createSignal<number | null>(null);
const [breakdown, setBreakdown] = createSignal<SymbolBreakdown | null>(null);
const [loadingBreakdown, setLoadingBreakdown] = createSignal(false);
const [hoveredRange, setHoveredRange] = createSignal<LineRange | null>(null);
const [selectedRange, setSelectedRange] = createSignal<LineRange | null>(null);
const [quickJumpOpen, setQuickJumpOpen] = createSignal(false);

let loadGen = 0;
let focusGen = 0;

function errorText(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

export async function openProjectInArchitecture(rootPath: string): Promise<void> {
  if (!api.isDesktopRuntime()) return;
  const gen = ++loadGen;
  setIndexing(true);
  setError(null);
  clearSnippetCache();
  try {
    const summary = await api.registerProject(rootPath);
    if (gen !== loadGen) return;
    projectStore.setProjectPath(rootPath);
    repositoryHistoryStore.remember(rootPath);
    setProject(summary);
    const stats = await api.indexProject(summary.id);
    if (gen !== loadGen) return;
    const [fresh, discovered] = await Promise.all([
      api.getProjectOverview(summary.id),
      api.getSystemFlows(summary.id),
    ]);
    if (gen !== loadGen) return;
    batch(() => {
      setProject(fresh);
      setLastStats(stats);
      setFlows(discovered);
      setActiveFlowTitle(null);
      setSpine([]);
      setFocusedSymbolId(null);
      setBreakdown(null);
      setHoveredRange(null);
      setSelectedRange(null);
    });
  } catch (err) {
    if (gen === loadGen) setError(errorText(err));
  } finally {
    if (gen === loadGen) setIndexing(false);
  }
}

export async function syncArchitecturePaths(paths: readonly string[] | null): Promise<void> {
  const current = project();
  if (!current || !api.isDesktopRuntime() || indexing() || syncing()) return;
  setSyncing(true);
  try {
    const stats = paths && paths.length > 0
      ? await api.syncProjectPaths(current.id, paths)
      : await api.indexProject(current.id);
    if (project()?.id !== current.id) return;
    if (stats.filesParsed === 0 && stats.filesRemoved === 0) return;

    clearSnippetCache();
    const [fresh, discovered] = await Promise.all([
      api.getProjectOverview(current.id),
      api.getSystemFlows(current.id),
    ]);
    if (project()?.id !== current.id) return;

    let refreshedBreakdown = breakdown();
    const focused = focusedSymbolId();
    if (focused !== null) {
      try {
        refreshedBreakdown = await api.getSymbolBreakdown(current.id, focused);
      } catch {
        const prev = breakdown()?.symbol;
        if (prev) {
          const hits = await api.searchCode(current.id, prev.name, 15).catch(() => []);
          const match = hits.find((h) => h.relPath === prev.relPath && h.qualifiedName === prev.qualifiedName);
          if (match) {
            refreshedBreakdown = await api.getSymbolBreakdown(current.id, match.symbolId).catch(() => null);
            if (refreshedBreakdown) setFocusedSymbolId(match.symbolId);
          }
        }
      }
    }

    batch(() => {
      setProject(fresh);
      setLastStats(stats);
      setFlows(discovered);
      if (refreshedBreakdown) setBreakdown(refreshedBreakdown);
    });
  } catch {
    // Background watcher sync remains quiet.
  } finally {
    setSyncing(false);
  }
}

export async function openSystemFlow(flow: SystemFlow): Promise<void> {
  batch(() => {
    setActiveFlowTitle(flow.title);
    setSpine(flow.steps);
    setHoveredRange(null);
    setSelectedRange(null);
  });
  await focusSymbol(flow.entrySymbolId, false);
}

export async function focusSymbol(symbolId: number, appendToSpine = true, edgeKind?: string | null): Promise<void> {
  const current = project();
  if (!current) return;
  const gen = ++focusGen;
  setLoadingBreakdown(true);
  setError(null);
  try {
    const data = await api.getSymbolBreakdown(current.id, symbolId);
    if (gen !== focusGen) return;
    batch(() => {
      setFocusedSymbolId(symbolId);
      setBreakdown(data);
      setHoveredRange(null);
      setSelectedRange(null);
      if (!activeFlowTitle()) {
        setActiveFlowTitle(data.symbol.qualifiedName);
      }
      if (appendToSpine) {
        const currentSpine = spine();
        if (!currentSpine.some((step) => step.symbolId === symbolId)) {
          setSpine([...currentSpine, { ...data.symbol, edgeKind: edgeKind ?? null }]);
        }
      }
    });
  } catch (err) {
    if (gen === focusGen) setError(errorText(err));
  } finally {
    if (gen === focusGen) setLoadingBreakdown(false);
  }
}

export async function openSymbolAsFlow(symbolId: number): Promise<void> {
  const current = project();
  if (!current) return;
  const matchingFlow = flows().find((flow) => flow.steps.some((step) => step.symbolId === symbolId));
  if (matchingFlow) {
    batch(() => {
      setActiveFlowTitle(matchingFlow.title);
      setSpine(matchingFlow.steps);
    });
    await focusSymbol(symbolId, false);
    return;
  }
  batch(() => {
    setActiveFlowTitle(null);
    setSpine([]);
  });
  await focusSymbol(symbolId, true);
}

export async function openSymbolsGroupAsFlow(title: string, symbolIds: readonly number[]): Promise<void> {
  const current = project();
  const unique = [...new Set(symbolIds)];
  if (!current || unique.length === 0) return;
  const breakdowns = await Promise.all(
    unique.slice(0, 8).map((id) => api.getSymbolBreakdown(current.id, id).catch(() => null)),
  );
  const valid = breakdowns.filter((b): b is SymbolBreakdown => b !== null);
  if (valid.length === 0) return;
  batch(() => {
    setActiveFlowTitle(title);
    setSpine(valid.map((b) => b.symbol));
    setFocusedSymbolId(valid[0].symbol.symbolId);
    setBreakdown(valid[0]);
    setHoveredRange(null);
    setSelectedRange(null);
  });
}

export async function openFileInArchitecture(relPath: string): Promise<void> {
  const current = project();
  if (!current) return;
  const normalized = relPath.replace(/\\/g, "/");
  const hits = await api.searchCode(current.id, normalized.split("/").at(-1) ?? normalized, 20).catch(() => []);
  const match = hits.find((h) => h.relPath === normalized) ?? hits[0];
  if (match) {
    await openSymbolAsFlow(match.symbolId);
  }
}

export function backToOverview() {
  batch(() => {
    setActiveFlowTitle(null);
    setSpine([]);
    setFocusedSymbolId(null);
    setBreakdown(null);
    setHoveredRange(null);
    setSelectedRange(null);
  });
}

export const architectureStore = {
  project,
  lastStats,
  indexing,
  syncing,
  error,
  flows,
  activeFlowTitle,
  spine,
  focusedSymbolId,
  breakdown,
  loadingBreakdown,
  hoveredRange,
  setHoveredRange,
  selectedRange,
  setSelectedRange,
  quickJumpOpen,
  setQuickJumpOpen,
};
