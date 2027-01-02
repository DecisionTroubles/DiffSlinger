import { batch, createSignal } from "solid-js";
import { recordTrailVisit } from "../../lib/readerTrail";
import { projectStore } from "../project/projectStore";
import { repositoryHistoryStore } from "../repositories/repositoryHistoryStore";
import * as api from "./exploreApi";
import type {
  BlueprintDisplayMode,
  CodeNote,
  CreateCodeNoteRequest,
  FileSymbolItem,
  IndexStats,
  ModuleXRay,
  NoteKind,
  PathfinderResult,
  ProjectBlueprint,
  ProjectSummary,
  ReadingMark,
  SymbolReaderData,
  SystemFlow,
  TrailNode,
  ZoomLevel,
} from "./exploreTypes";
import { clearSnippetCache } from "./snippetCache";

const [project, setProject] = createSignal<ProjectSummary | null>(null);
const [lastStats, setLastStats] = createSignal<IndexStats | null>(null);
const [indexing, setIndexing] = createSignal(false);
const [syncing, setSyncing] = createSignal(false);
const [error, setError] = createSignal<string | null>(null);

// Unified 3-level Macro -> Meso -> Micro zoom state
const [zoomLevel, setZoomLevel] = createSignal<ZoomLevel>("blueprint");
const [blueprintMode, setBlueprintMode] = createSignal<BlueprintDisplayMode>("graph");
const [blueprint, setBlueprint] = createSignal<ProjectBlueprint | null>(null);
const [activeModulePath, setActiveModulePath] = createSignal<string | null>(null);
const [moduleHistory, setModuleHistory] = createSignal<string[]>([]);
const [moduleXRay, setModuleXRay] = createSignal<ModuleXRay | null>(null);
const [loadingView, setLoadingView] = createSignal(false);

// Level 3 (Calm Code Reader) state
const [activeSymbol, setActiveSymbol] = createSignal<SymbolReaderData | null>(null);
const [fileSymbols, setFileSymbols] = createSignal<FileSymbolItem[]>([]);
const [signalFocus, setSignalFocus] = createSignal(false);
const [highlightedLine, setHighlightedLine] = createSignal<number | null>(null);
const [upstreamPaths, setUpstreamPaths] = createSignal<PathfinderResult | null>(null);
const [loadingPaths, setLoadingPaths] = createSignal(false);

// Multi-anchor code notes + global navigator
const [codeNotes, setCodeNotes] = createSignal<CodeNote[]>([]);
const [notesDrawerOpen, setNotesDrawerOpen] = createSignal(false);

// Trail, reading marks, quick jump & flows
const [trailNodes, setTrailNodes] = createSignal<TrailNode[]>([]);
const [activeTrailId, setActiveTrailId] = createSignal<string | null>(null);
const [readingMarks, setReadingMarks] = createSignal<Map<number, ReadingMark>>(new Map());
const [flows, setFlows] = createSignal<SystemFlow[]>([]);
const [quickJumpOpen, setQuickJumpOpen] = createSignal(false);

const readerCache = new Map<number, SymbolReaderData>();
let loadGen = 0;
let navGen = 0;
let trailSeq = 0;

function errorText(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

function nextTrailId(): string {
  return `trail-${++trailSeq}`;
}

function modulePathForFile(relPath: string): string | null {
  const bp = blueprint();
  if (!bp) return null;
  const normalized = relPath.replace(/\\/g, "/");
  let best: string | null = null;
  for (const mod of bp.modules) {
    if (
      normalized.startsWith(`${mod.path}/`) &&
      (!best || mod.path.length > best.length)
    ) {
      best = mod.path;
    }
  }
  return best ?? bp.modules[0]?.path ?? null;
}

export async function fetchSymbolReader(
  symbolId: number,
  forceRefresh = false,
): Promise<SymbolReaderData | null> {
  const current = project();
  if (!current || !api.isDesktopRuntime()) return null;
  if (!forceRefresh) {
    const cached = readerCache.get(symbolId);
    if (cached) return cached;
  }
  const data = await api.getSymbolReaderData(current.id, symbolId);
  readerCache.set(symbolId, data);
  return data;
}

export async function openProjectInArchitecture(rootPath: string): Promise<void> {
  if (!api.isDesktopRuntime()) return;
  const gen = ++loadGen;
  setIndexing(true);
  setError(null);
  clearSnippetCache();
  readerCache.clear();
  try {
    const summary = await api.registerProject(rootPath);
    if (gen !== loadGen) return;
    projectStore.setProjectPath(rootPath);
    repositoryHistoryStore.remember(rootPath);
    setProject(summary);
    const stats = await api.indexProject(summary.id);
    if (gen !== loadGen) return;
    const [fresh, freshBp, discovered, marks, notes] = await Promise.all([
      api.getProjectOverview(summary.id),
      api.getProjectBlueprint(summary.id),
      api.getSystemFlows(summary.id),
      api.listReadingMarks(summary.id),
      api.listCodeNotes(summary.id),
    ]);
    if (gen !== loadGen) return;
    const markMap = new Map<number, ReadingMark>();
    for (const m of marks) markMap.set(m.symbolId, m);
    const hasEdges = freshBp.modules.some((m) => m.outgoing.length > 0);
    batch(() => {
      setProject(fresh);
      setLastStats(stats);
      setBlueprint(freshBp);
      setBlueprintMode(freshBp.isWorkspace || hasEdges ? "graph" : "layers");
      setFlows(discovered);
      setReadingMarks(markMap);
      setCodeNotes(notes);
      setZoomLevel("blueprint");
      setActiveModulePath(null);
      setModuleHistory([]);
      setModuleXRay(null);
      setActiveSymbol(null);
      setFileSymbols([]);
      setHighlightedLine(null);
      setUpstreamPaths(null);
      setTrailNodes([]);
      setActiveTrailId(null);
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
    const stats =
      paths && paths.length > 0
        ? await api.syncProjectPaths(current.id, paths)
        : await api.indexProject(current.id);
    if (project()?.id !== current.id) return;
    if (stats.filesParsed === 0 && stats.filesRemoved === 0) return;

    clearSnippetCache();
    readerCache.clear();
    const [fresh, freshBp, discovered, marks, notes] = await Promise.all([
      api.getProjectOverview(current.id),
      api.getProjectBlueprint(current.id),
      api.getSystemFlows(current.id),
      api.listReadingMarks(current.id),
      api.listCodeNotes(current.id),
    ]);
    if (project()?.id !== current.id) return;
    const markMap = new Map<number, ReadingMark>();
    for (const m of marks) markMap.set(m.symbolId, m);

    const modPath = activeModulePath();
    const refreshedXRay = modPath
      ? await api.getModuleXRay(current.id, modPath).catch(() => null)
      : null;
    const currentSym = activeSymbol();
    const refreshedSym = currentSym
      ? await api
          .getSymbolReaderData(current.id, currentSym.symbol.symbolId)
          .catch(() => null)
      : null;

    batch(() => {
      setProject(fresh);
      setLastStats(stats);
      setBlueprint(freshBp);
      setFlows(discovered);
      setReadingMarks(markMap);
      setCodeNotes(notes);
      if (refreshedXRay) setModuleXRay(refreshedXRay);
      if (refreshedSym) setActiveSymbol(refreshedSym);
    });
  } catch {
    // Background watcher sync remains quiet.
  } finally {
    setSyncing(false);
  }
}

export function zoomToBlueprint() {
  batch(() => {
    setZoomLevel("blueprint");
    setModuleHistory([]);
    setUpstreamPaths(null);
    setHighlightedLine(null);
  });
}

export async function zoomToModule(modulePath: string, pushSubmodule = false): Promise<void> {
  const current = project();
  if (!current) return;
  const gen = ++navGen;
  setLoadingView(true);
  setError(null);
  try {
    const xray = await api.getModuleXRay(current.id, modulePath);
    if (gen !== navGen || project()?.id !== current.id) return;
    batch(() => {
      const prev = activeModulePath();
      if (pushSubmodule && prev && prev !== xray.path) {
        setModuleHistory((h) => (h.includes(prev) ? h : [...h, prev]));
      } else if (!pushSubmodule) {
        setModuleHistory([]);
      }
      setActiveModulePath(xray.path);
      setModuleXRay(xray);
      setZoomLevel("module");
      setUpstreamPaths(null);
      setHighlightedLine(null);
    });
  } catch (err) {
    if (gen === navGen) setError(errorText(err));
  } finally {
    if (gen === navGen) setLoadingView(false);
  }
}

export async function zoomToSymbol(
  symbolId: number,
  options?: { modulePath?: string | null; edgeKind?: string | null; focusLine?: number | null },
): Promise<void> {
  const current = project();
  if (!current) return;
  const gen = ++navGen;
  setLoadingView(true);
  setError(null);
  try {
    const data = await fetchSymbolReader(symbolId);
    if (!data || gen !== navGen || project()?.id !== current.id) return;
    const syms = await api
      .listFileSymbols(current.id, data.symbol.fileId)
      .catch(() => []);
    if (gen !== navGen) return;

    const resolvedMod =
      options?.modulePath ?? modulePathForFile(data.symbol.relPath) ?? activeModulePath();
    const visit = recordTrailVisit(
      trailNodes(),
      {
        symbolId: data.symbol.symbolId,
        name: data.symbol.name,
        qualifiedName: data.symbol.qualifiedName,
        layer: data.symbol.layer,
        relPath: data.symbol.relPath,
        startLine: data.symbol.startLine,
        edgeKind: options?.edgeKind ?? null,
        parentId: activeTrailId(),
      },
      nextTrailId,
    );

    batch(() => {
      if (resolvedMod) setActiveModulePath(resolvedMod);
      setActiveSymbol(data);
      setFileSymbols(syms);
      setHighlightedLine(options?.focusLine ?? null);
      setUpstreamPaths(null);
      setTrailNodes(visit.nodes);
      setActiveTrailId(visit.activeId);
      setZoomLevel("code");
    });
  } catch (err) {
    if (gen === navGen) setError(errorText(err));
  } finally {
    if (gen === navGen) setLoadingView(false);
  }
}

export async function zoomOutOneLevel(): Promise<void> {
  const level = zoomLevel();
  if (level === "code") {
    const mod = activeModulePath();
    if (mod) {
      await zoomToModule(mod);
    } else {
      zoomToBlueprint();
    }
  } else if (level === "module") {
    const hist = moduleHistory();
    if (hist.length > 0) {
      const parent = hist[hist.length - 1];
      setModuleHistory(hist.slice(0, -1));
      await zoomToModule(parent, false);
    } else {
      zoomToBlueprint();
    }
  }
}

export async function tracePathsToActiveSymbol(): Promise<void> {
  const current = project();
  const sym = activeSymbol();
  if (!current || !sym) return;
  setLoadingPaths(true);
  try {
    const res = await api.findReachabilityPaths(
      current.id,
      null,
      sym.symbol.symbolId,
      null,
      6,
    );
    if (activeSymbol()?.symbol.symbolId === sym.symbol.symbolId) {
      setUpstreamPaths(res);
    }
  } finally {
    setLoadingPaths(false);
  }
}

export async function updateReadingMark(
  symbolId: number,
  understood: boolean,
  note: string,
): Promise<void> {
  const current = project();
  if (!current) return;
  try {
    const saved = await api.setReadingMark(current.id, symbolId, understood, note);
    const cached = readerCache.get(symbolId);
    if (cached) {
      readerCache.set(symbolId, { ...cached, understood: saved.understood, note: saved.note });
    }
    batch(() => {
      setReadingMarks((prev) => {
        const next = new Map(prev);
        if (!saved.understood && !saved.note) next.delete(symbolId);
        else next.set(symbolId, saved);
        return next;
      });
      const cur = activeSymbol();
      if (cur && cur.symbol.symbolId === symbolId) {
        setActiveSymbol({ ...cur, understood: saved.understood, note: saved.note });
      }
    });
    void api
      .getProjectBlueprint(current.id)
      .then((freshBp) => {
        if (project()?.id === current.id) setBlueprint(freshBp);
      })
      .catch(() => {});
  } catch (err) {
    setError(errorText(err));
  }
}

export async function addCodeNote(
  req: Omit<CreateCodeNoteRequest, "projectId">,
): Promise<CodeNote | null> {
  const current = project();
  if (!current) return null;
  try {
    const created = await api.createCodeNote({ ...req, projectId: current.id });
    setCodeNotes((prev) => [created, ...prev]);
    void api
      .getProjectBlueprint(current.id)
      .then((freshBp) => {
        if (project()?.id === current.id) setBlueprint(freshBp);
      })
      .catch(() => {});
    return created;
  } catch (err) {
    setError(errorText(err));
    return null;
  }
}

export async function editCodeNote(noteId: number, kind: NoteKind, body: string): Promise<void> {
  try {
    const updated = await api.updateCodeNote(noteId, kind, body);
    setCodeNotes((prev) => prev.map((n) => (n.id === noteId ? updated : n)));
  } catch (err) {
    setError(errorText(err));
  }
}

export async function removeCodeNote(noteId: number): Promise<void> {
  const current = project();
  try {
    await api.deleteCodeNote(noteId);
    setCodeNotes((prev) => prev.filter((n) => n.id !== noteId));
    if (current) {
      void api
        .getProjectBlueprint(current.id)
        .then((freshBp) => {
          if (project()?.id === current.id) setBlueprint(freshBp);
        })
        .catch(() => {});
    }
  } catch (err) {
    setError(errorText(err));
  }
}

export async function navigateToNote(note: CodeNote): Promise<void> {
  if (note.anchorKind === "module" && note.modulePath) {
    await zoomToModule(note.modulePath);
    return;
  }
  if (note.symbolId !== null) {
    await zoomToSymbol(note.symbolId, {
      modulePath: note.modulePath,
      focusLine: note.startLine,
    });
    return;
  }
  if (note.relPath) {
    await openFileInArchitecture(note.relPath);
    if (note.startLine !== null) setHighlightedLine(note.startLine);
    return;
  }
  if (note.modulePath) {
    await zoomToModule(note.modulePath);
  }
}

// Compatibility exports used by PatternsPage, DiffToolbar, and QuickJump.
export async function openSystemFlow(flow: SystemFlow): Promise<void> {
  await zoomToSymbol(flow.entrySymbolId);
}

export async function openSymbolAsFlow(symbolId: number): Promise<void> {
  await zoomToSymbol(symbolId);
}

export async function openSymbolsGroupAsFlow(
  _title: string,
  symbolIds: readonly number[],
): Promise<void> {
  if (symbolIds.length > 0) await zoomToSymbol(symbolIds[0]);
}

export async function openFileInArchitecture(relPath: string): Promise<void> {
  const current = project();
  if (!current) return;
  const normalized = relPath.replace(/\\/g, "/");
  const hits = await api
    .searchCode(current.id, normalized.split("/").at(-1) ?? normalized, 20)
    .catch(() => []);
  const match = hits.find((h) => h.relPath === normalized) ?? hits[0];
  if (match) {
    await zoomToSymbol(match.symbolId);
  }
}

export function backToOverview() {
  zoomToBlueprint();
}

export const architectureStore = {
  project,
  lastStats,
  indexing,
  syncing,
  error,
  zoomLevel,
  blueprintMode,
  setBlueprintMode,
  blueprint,
  activeModulePath,
  moduleHistory,
  moduleXRay,
  loadingView,
  activeSymbol,
  fileSymbols,
  signalFocus,
  setSignalFocus,
  highlightedLine,
  setHighlightedLine,
  upstreamPaths,
  loadingPaths,
  codeNotes,
  notesDrawerOpen,
  setNotesDrawerOpen,
  trailNodes,
  activeTrailId,
  setActiveTrailId,
  readingMarks,
  flows,
  quickJumpOpen,
  setQuickJumpOpen,
};
