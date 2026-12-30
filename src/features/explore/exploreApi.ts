import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  BoardPayload,
  BoardSummary,
  ClusterEntry,
  CodeSpan,
  FileSymbolItem,
  IndexStats,
  Landscape,
  LoadedBoard,
  Neighborhood,
  PatternCard,
  PatternDetail,
  PatternEditRequest,
  ProjectSummary,
  SearchHit,
  SymbolBreakdown,
  SystemFlow,
  TraceResult,
} from "./exploreTypes";

export function isDesktopRuntime(): boolean {
  return "__TAURI_INTERNALS__" in window;
}

export async function pickProjectFolder(): Promise<string | null> {
  if (!isDesktopRuntime()) return null;
  const selected = await open({ directory: true, multiple: false, title: "Open project folder" });
  return typeof selected === "string" ? selected : null;
}

export const registerProject = (rootPath: string) =>
  invoke<ProjectSummary>("register_project", { rootPath });

export const indexProject = (projectId: number) =>
  invoke<IndexStats>("index_project", { projectId });

export const syncProjectPaths = (projectId: number, paths: readonly string[]) =>
  invoke<IndexStats>("sync_project_paths", { projectId, paths });

export const getProjectOverview = (projectId: number) =>
  invoke<ProjectSummary>("get_project_overview", { projectId });

export const searchCode = (projectId: number, query: string, limit = 30) =>
  invoke<SearchHit[]>("search_code", { projectId, query, limit });

export const listClusters = (projectId: number, prefix: string) =>
  invoke<ClusterEntry[]>("list_clusters", { projectId, prefix });

export const getNeighborhood = (
  projectId: number,
  focusKind: "symbol" | "file",
  focusId: number,
  maxNeighbors = 30,
) => invoke<Neighborhood>("get_neighborhood", { projectId, focusKind, focusId, maxNeighbors });

export const getCodeSpan = (
  projectId: number,
  fileId: number,
  startLine: number,
  endLine: number,
  contextLines = 4,
) => invoke<CodeSpan>("get_code_span", { projectId, fileId, startLine, endLine, contextLines });

export const getLandscape = (projectId: number, prefix: string) =>
  invoke<Landscape>("get_landscape", { projectId, prefix });

export const listFileSymbols = (projectId: number, fileId: number) =>
  invoke<FileSymbolItem[]>("list_file_symbols", { projectId, fileId });

export const expandTrace = (
  projectId: number,
  rootSymbolId: number,
  direction: "outgoing" | "incoming" | "both",
  maxDepth = 2,
  maxNodes = 10,
) => invoke<TraceResult>("expand_trace", { projectId, rootSymbolId, direction, maxDepth, maxNodes });

export const listBoards = (projectId: number) =>
  invoke<BoardSummary[]>("list_boards", { projectId });

export const saveBoard = (board: BoardPayload) =>
  invoke<BoardSummary>("save_board", { board });

export const loadBoard = (boardId: number) =>
  invoke<LoadedBoard>("load_board", { boardId });

export const deleteBoard = (boardId: number) =>
  invoke<void>("delete_board", { boardId });

export const listPatterns = (projectId: number | null, query: string, includeDismissed = false) =>
  invoke<PatternCard[]>("list_patterns", { projectId, query, includeDismissed });

export const getPatternDetail = (occurrenceId: string) =>
  invoke<PatternDetail>("get_pattern_detail", { occurrenceId });

export const updatePatternOccurrence = (edit: PatternEditRequest) =>
  invoke<PatternDetail>("update_pattern_occurrence", { edit });

export const setPatternDismissed = (occurrenceId: string, dismissed: boolean) =>
  invoke<void>("set_pattern_dismissed", { occurrenceId, dismissed });

export const getSystemFlows = (projectId: number) =>
  invoke<SystemFlow[]>("get_system_flows", { projectId });

export const getSymbolBreakdown = (projectId: number, symbolId: number) =>
  invoke<SymbolBreakdown>("get_symbol_breakdown", { projectId, symbolId });
