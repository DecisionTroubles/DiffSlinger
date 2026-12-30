import { batch, createSignal } from "solid-js";
import { createStore, reconcile } from "solid-js/store";
import type { ChangedFile, CommitSummary, DiffMode, DiffRow, GitWorkspaceSummary, ReviewSource } from "../../domain/review";
import { emptySource } from "../../domain/reviewSources";
import { projectStore } from "../project/projectStore";

const [selectedFileId, setSelectedFileId] = createSignal("");
const [diffMode, setDiffMode] = createSignal<DiffMode>("unified");
const [sidebarOpen, setSidebarOpen] = createSignal(true);
const [loading, setLoading] = createSignal(false);
const [error, setError] = createSignal<string | null>(null);
const [viewedFiles, setViewedFiles] = createSignal(new Set<string>());
const [historyOpen, setHistoryOpen] = createSignal(false);
const [mapOpen, setMapOpen] = createSignal(false);
const [gitWorkspace, setGitWorkspace] = createSignal<GitWorkspaceSummary | null>(null);
const [source, setSource] = createStore<ReviewSource>(emptySource);
const [files, setFiles] = createStore<ChangedFile[]>([]);
const [rows, setRows] = createStore<DiffRow[]>([]);
const [rowsRevision, setRowsRevision] = createSignal(0);
const [commits, setCommits] = createStore<CommitSummary[]>([]);

const selectedFile = () => files.find((file) => file.id === selectedFileId()) ?? files[0];

function replaceRows(nextRows: DiffRow[]) {
  setRows(reconcile(nextRows));
  setRowsRevision((revision) => revision + 1);
}

function toggleViewed(fileId = selectedFileId()) {
  if (!fileId) return;
  setViewedFiles((current) => {
    const next = new Set(current);
    if (next.has(fileId)) next.delete(fileId);
    else next.add(fileId);
    return next;
  });
}

function moveFile(offset: number) {
  if (!files.length) return;
  const current = files.findIndex((file) => file.id === selectedFileId());
  const next = Math.min(files.length - 1, Math.max(0, current + offset));
  setSelectedFileId(files[next].id);
}

function loadReview(nextSource: ReviewSource, nextFiles: ChangedFile[], nextRows: DiffRow[], path: string) {
  batch(() => {
    const normalized = path || null;
    if (normalized !== projectStore.projectPath()) {
      setCommits([]);
      setGitWorkspace(null);
      setHistoryOpen(false);
    }
    setSelectedFileId(nextFiles[0]?.id ?? "");
    setSource(reconcile(nextSource));
    setFiles(reconcile(nextFiles));
    replaceRows(nextRows);
    projectStore.setProjectPath(normalized);
    setViewedFiles(new Set<string>());
  });
}

function clearReview(nextSource: ReviewSource, path: string) {
  loadReview(nextSource, [], [], path);
}

function refreshReview(nextSource: ReviewSource, nextFiles: ChangedFile[], nextRows: DiffRow[] | undefined, path: string) {
  batch(() => {
    const nextSelected = nextFiles.some((file) => file.id === selectedFileId())
      ? selectedFileId()
      : nextFiles[0]?.id ?? "";
    setSelectedFileId(nextSelected);
    setSource(reconcile(nextSource));
    setFiles(reconcile(nextFiles));
    if (nextRows) replaceRows(nextRows);
    projectStore.setProjectPath(path || null);
  });
}

export const reviewStore = {
  source,
  files,
  rows,
  rowsRevision,
  sourceKind: () => source.kind,
  selectedFileId,
  setSelectedFileId,
  selectedFile,
  diffMode,
  setDiffMode,
  sidebarOpen,
  setSidebarOpen,
  repositoryPath: projectStore.projectPath,
  loading,
  setLoading,
  error,
  setError,
  viewedFiles,
  commits,
  setCommits: (nextCommits: CommitSummary[]) => setCommits(reconcile(nextCommits)),
  selectedCommitHash: () => source.kind === "commit" ? source.head ?? "" : "",
  historyOpen,
  setHistoryOpen,
  mapOpen,
  setMapOpen,
  gitWorkspace,
  setGitWorkspace,
  toggleViewed,
  moveFile,
  loadReview,
  refreshReview,
  clearReview,
  setRows: replaceRows,
};
