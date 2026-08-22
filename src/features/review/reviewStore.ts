import { batch, createSignal } from "solid-js";
import { createStore, reconcile } from "solid-js/store";
import type { ChangedFile, CommitSummary, DiffMode, DiffRow, GitWorkspaceSummary, ReviewSource, SourceKind, StepSummary } from "../../domain/review";
import { emptySource } from "../../domain/reviewSources";

const [sourceKind, setSourceKind] = createSignal<SourceKind>(emptySource.kind);
const [selectedFileId, setSelectedFileId] = createSignal("");
const [diffMode, setDiffMode] = createSignal<DiffMode>("unified");
const [sidebarOpen, setSidebarOpen] = createSignal(true);
const [repositoryPath, setRepositoryPath] = createSignal<string | null>(null);
const [loading, setLoading] = createSignal(false);
const [error, setError] = createSignal<string | null>(null);
const [viewedFiles, setViewedFiles] = createSignal(new Set<string>());
const [selectedCommitHash, setSelectedCommitHash] = createSignal("");
const [selectedStepId, setSelectedStepId] = createSignal("");
const [historyOpen, setHistoryOpen] = createSignal(false);
const [mapOpen, setMapOpen] = createSignal(false);
const [gitWorkspace, setGitWorkspace] = createSignal<GitWorkspaceSummary | null>(null);
const [source, setSource] = createStore<ReviewSource>(emptySource);
const [files, setFiles] = createStore<ChangedFile[]>([]);
const [rows, setRows] = createStore<DiffRow[]>([]);
const [rowsRevision, setRowsRevision] = createSignal(0);
const [commits, setCommits] = createStore<CommitSummary[]>([]);
const [steps, setSteps] = createStore<StepSummary[]>([]);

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
  const ids = files.map((file) => file.id);
  // Keep raw order for direct store helper; repositoryController owns grouped order
  const current = ids.indexOf(selectedFileId());
  const next = Math.min(ids.length - 1, Math.max(0, (current === -1 ? 0 : current + offset)));
  const target = files[next];
  if (target) setSelectedFileId(target.id);
}

function loadReview(nextSource: ReviewSource, nextFiles: ChangedFile[], nextRows: DiffRow[], path: string) {
  batch(() => {
    setSelectedFileId(nextFiles[0]?.id ?? "");
    setSource(reconcile(nextSource));
    setFiles(reconcile(nextFiles));
    replaceRows(nextRows);
    setRepositoryPath(path);
    setSourceKind(nextSource.kind);
    setViewedFiles(new Set<string>());
  });
}

function clearReview(nextSource: ReviewSource, path: string) {
  loadReview(nextSource, [], [], path);
}

function refreshReview(nextSource: ReviewSource, nextFiles: ChangedFile[], nextRows: DiffRow[], path: string) {
  batch(() => {
    const nextSelected = nextFiles.some((file) => file.id === selectedFileId())
      ? selectedFileId()
      : nextFiles[0]?.id ?? "";
    setSelectedFileId(nextSelected);
    setSource(reconcile(nextSource));
    setFiles(reconcile(nextFiles));
    replaceRows(nextRows);
    setRepositoryPath(path);
  });
}

export const reviewStore = {
  source,
  files,
  rows,
  rowsRevision,
  sourceKind,
  setSourceKind,
  selectedFileId,
  setSelectedFileId,
  selectedFile,
  diffMode,
  setDiffMode,
  sidebarOpen,
  setSidebarOpen,
  repositoryPath,
  loading,
  setLoading,
  error,
  setError,
  viewedFiles,
  commits,
  setCommits: (nextCommits: CommitSummary[]) => setCommits(reconcile(nextCommits)),
  selectedCommitHash,
  setSelectedCommitHash,
  historyOpen,
  setHistoryOpen,
  mapOpen,
  setMapOpen,
  gitWorkspace,
  setGitWorkspace,
  steps,
  setSteps: (nextSteps: StepSummary[]) => setSteps(reconcile(nextSteps)),
  addStep: (step: StepSummary) => setSteps(steps.length, step),
  selectedStepId,
  setSelectedStepId,
  toggleViewed,
  moveFile,
  loadReview,
  refreshReview,
  clearReview,
  setRows: replaceRows,
};
