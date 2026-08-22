import { open } from "@tauri-apps/plugin-dialog";
import type { CommitSummary, ReviewSource, SourceKind, StepSummary } from "../../domain/review";
import { orderedFileIds } from "../../lib/fileGrouping";
import { parseUnifiedDiff } from "../../lib/parseUnifiedDiff";
import { getGitWorkspace, inspectRepository, listCommits, loadFileDiff, switchRepositoryBranch } from "../../services/repository";
import { repositoryHistoryStore } from "../repositories/repositoryHistoryStore";
import { settingsStore } from "../settings/settingsStore";
import { syntaxStore } from "../syntax/syntaxStore";
import { reviewStore } from "./reviewStore";

let loadGeneration = 0;
let pendingMoveTimeout: number | undefined;

export async function chooseRepository(): Promise<void> {
  if (!("__TAURI_INTERNALS__" in window)) {
    reviewStore.setError("Repository picker is available in desktop build.");
    return;
  }
  const selected = await open({ directory: true, multiple: false, title: "Open Git repository" });
  if (typeof selected === "string") await openRepository(selected);
}

export async function openRepository(repositoryPath: string): Promise<void> {
  const loaded = await loadSource(repositoryPath, "working-tree");
  if (loaded) repositoryHistoryStore.remember(repositoryPath);
}

export async function selectReviewSource(kind: SourceKind): Promise<void> {
  const repositoryPath = reviewStore.repositoryPath();
  reviewStore.setSourceKind(kind);
  if (!repositoryPath) return;
  if (kind === "working-tree") {
    await loadSource(repositoryPath, kind);
    return;
  }
  if (kind === "commit") {
    await loadCommitHistory(repositoryPath);
    return;
  }
  if (kind === "agent-step") {
    await loadStepHistory(repositoryPath);
    return;
  }
  loadGeneration += 1;
  reviewStore.setCommits([]);
  reviewStore.setSelectedCommitHash("");
  reviewStore.clearReview(emptyAdapterSource(kind, repositoryName(repositoryPath)), repositoryPath);
  void syntaxStore.highlight("", null, null);
}

export async function selectCommit(hash: string): Promise<void> {
  const repositoryPath = reviewStore.repositoryPath();
  const commit = reviewStore.commits.find((item) => item.hash === hash);
  if (!repositoryPath || !commit) return;
  reviewStore.setSelectedCommitHash(hash);
  await loadSource(repositoryPath, "commit", commit);
}

export async function openCommitHistory(): Promise<void> {
  const repositoryPath = reviewStore.repositoryPath();
  if (!repositoryPath) return;
  if (reviewStore.sourceKind() !== "commit" || reviewStore.commits.length === 0) {
    await selectReviewSource("commit");
  }
  if (!reviewStore.error() && reviewStore.commits.length > 0) reviewStore.setHistoryOpen(true);
}

export async function selectStep(id: string): Promise<void> {
  const repositoryPath = reviewStore.repositoryPath();
  const step = reviewStore.steps.find((item) => item.id === id);
  if (!repositoryPath || !step) return;
  reviewStore.setSelectedStepId(id);
  await loadStepData(repositoryPath, step);
}

async function loadStepHistory(repositoryPath: string) {
  const selected = reviewStore.steps.find((item) => item.id === reviewStore.selectedStepId())
    ?? reviewStore.steps.at(-1);
  if (!selected) {
    reviewStore.clearReview(emptyAdapterSource("agent-step", repositoryName(repositoryPath)), repositoryPath);
    void syntaxStore.highlight("", null, null);
    return;
  }
  reviewStore.setSelectedStepId(selected.id);
  await loadStepData(repositoryPath, selected);
}

async function loadStepData(repositoryPath: string, step: StepSummary) {
  const generation = ++loadGeneration;
  reviewStore.setLoading(true);
  reviewStore.setError(null);
  const request = {
    repositoryPath,
    sourceKind: "agent-step" as const,
    base: step.base,
    head: step.head,
    contextLines: settingsStore.settings().contextLines,
    fullFile: settingsStore.settings().showFullFile,
  };
  try {
    const files = await inspectRepository(request);
    const firstPayload = files[0]
      ? await loadFileDiff({ ...request, filePath: files[0].path })
      : { diff: "", oldContent: "", newContent: "" };
    if (generation !== loadGeneration) return;
    reviewStore.loadReview(buildStepSource(repositoryPath, step), files, parseUnifiedDiff(firstPayload.diff), repositoryPath);
    reviewStore.setSelectedStepId(step.id);
    void syntaxStore.highlight(files[0]?.path ?? "", firstPayload.oldContent, firstPayload.newContent);
  } catch (error) {
    if (generation === loadGeneration) reviewStore.setError(errorMessage(error));
  } finally {
    if (generation === loadGeneration) reviewStore.setLoading(false);
  }
}

async function loadCommitHistory(repositoryPath: string) {
  const generation = ++loadGeneration;
  reviewStore.setLoading(true);
  reviewStore.setError(null);
  try {
    const [commits, workspace] = await Promise.all([listCommits(repositoryPath), getGitWorkspace(repositoryPath)]);
    if (generation !== loadGeneration) return;
    reviewStore.setCommits(commits);
    reviewStore.setGitWorkspace(workspace);
    const selected = commits.find((item) => item.hash === reviewStore.selectedCommitHash()) ?? commits[0];
    if (!selected) {
      reviewStore.clearReview(emptyCommitSource(repositoryName(repositoryPath)), repositoryPath);
      return;
    }
    reviewStore.setSelectedCommitHash(selected.hash);
    await loadSourceData(repositoryPath, "commit", selected, generation);
  } catch (error) {
    if (generation === loadGeneration) reviewStore.setError(errorMessage(error));
  } finally {
    if (generation === loadGeneration) reviewStore.setLoading(false);
  }
}

export async function switchBranch(branch: string): Promise<void> {
  const repositoryPath = reviewStore.repositoryPath();
  if (!repositoryPath || branch === reviewStore.gitWorkspace()?.currentBranch) return;
  reviewStore.setLoading(true);
  reviewStore.setError(null);
  try {
    const workspace = await switchRepositoryBranch(repositoryPath, branch);
    reviewStore.setGitWorkspace(workspace);
    reviewStore.setSelectedCommitHash("");
    await loadCommitHistory(repositoryPath);
  } catch (error) {
    reviewStore.setError(errorMessage(error));
  } finally {
    reviewStore.setLoading(false);
  }
}

async function loadSource(repositoryPath: string, kind: "working-tree" | "commit", commit?: CommitSummary): Promise<boolean> {
  const generation = ++loadGeneration;
  reviewStore.setLoading(true);
  reviewStore.setError(null);
  if (kind === "working-tree") {
    reviewStore.setCommits([]);
    reviewStore.setSelectedCommitHash("");
  }
  try {
    await loadSourceData(repositoryPath, kind, commit, generation);
    return generation === loadGeneration;
  } catch (error) {
    if (generation === loadGeneration) reviewStore.setError(errorMessage(error));
    return false;
  } finally {
    if (generation === loadGeneration) reviewStore.setLoading(false);
  }
}

async function loadSourceData(repositoryPath: string, kind: "working-tree" | "commit", commit: CommitSummary | undefined, generation: number) {
  const request = {
    repositoryPath,
    sourceKind: kind,
    head: commit?.hash,
    contextLines: settingsStore.settings().contextLines,
    fullFile: settingsStore.settings().showFullFile,
  } as const;
  const files = await inspectRepository(request);
  const firstPayload = files[0]
    ? await loadFileDiff({ ...request, filePath: files[0].path })
    : { diff: "", oldContent: "", newContent: "" };
  if (generation !== loadGeneration) return;
  const source = buildSource(kind, repositoryPath, files, commit);
  reviewStore.loadReview(source, files, parseUnifiedDiff(firstPayload.diff), repositoryPath);
  void syntaxStore.highlight(files[0]?.path ?? "", firstPayload.oldContent, firstPayload.newContent);
}

export async function selectReviewFile(fileId: string): Promise<void> {
  if (!fileId) return;
  const repositoryPath = reviewStore.repositoryPath();
  const file = reviewStore.files.find((candidate) => candidate.id === fileId);
  if (!repositoryPath || !file) return;
  if (pendingMoveTimeout !== undefined) {
    window.clearTimeout(pendingMoveTimeout);
    pendingMoveTimeout = undefined;
  }
  const generation = ++loadGeneration;
  reviewStore.setSelectedFileId(fileId);
  reviewStore.setRows([]);
  void syntaxStore.highlight("", null, null);

  reviewStore.setLoading(true);
  reviewStore.setError(null);
  try {
    const step = reviewStore.steps.find((item) => item.id === reviewStore.selectedStepId());
    const payload = await loadFileDiff({
      repositoryPath,
      sourceKind: reviewStore.sourceKind(),
      base: reviewStore.sourceKind() === "agent-step" ? step?.base : undefined,
      head: reviewStore.sourceKind() === "agent-step" ? step?.head : reviewStore.selectedCommitHash() || undefined,
      contextLines: settingsStore.settings().contextLines,
      fullFile: settingsStore.settings().showFullFile,
      filePath: file.path,
    });
    if (generation !== loadGeneration) return;
    if (reviewStore.sourceKind() === "working-tree" && !payload.diff.trim()) {
      await refreshWorkingTree();
      return;
    }
    reviewStore.setRows(parseUnifiedDiff(payload.diff));
    void syntaxStore.highlight(file.path, payload.oldContent, payload.newContent);
  } catch (error) {
    if (generation === loadGeneration) reviewStore.setError(errorMessage(error));
  } finally {
    if (generation === loadGeneration) reviewStore.setLoading(false);
  }
}

export async function refreshWorkingTree(): Promise<void> {
  if (reviewStore.sourceKind() !== "working-tree") return;
  const repositoryPath = reviewStore.repositoryPath();
  if (!repositoryPath) return;
  const generation = ++loadGeneration;
  const request = {
    repositoryPath,
    sourceKind: "working-tree" as const,
    contextLines: settingsStore.settings().contextLines,
    fullFile: settingsStore.settings().showFullFile,
  };
  try {
    let files = await inspectRepository(request);
    let selected = files.find((file) => file.id === reviewStore.selectedFileId()) ?? files[0];
    let payload = selected
      ? await loadFileDiff({ ...request, filePath: selected.path })
      : { diff: "", oldContent: "", newContent: "" };
    if (selected && !payload.diff.trim()) {
      files = await inspectRepository(request);
      selected = files.find((file) => file.id === reviewStore.selectedFileId()) ?? files[0];
      payload = selected
        ? await loadFileDiff({ ...request, filePath: selected.path })
        : { diff: "", oldContent: "", newContent: "" };
    }
    if (generation !== loadGeneration) return;
    reviewStore.setError(null);
    reviewStore.refreshReview(buildSource("working-tree", repositoryPath, files), files, parseUnifiedDiff(payload.diff), repositoryPath);
    void syntaxStore.highlight(selected?.path ?? "", payload.oldContent, payload.newContent);
  } catch (error) {
    if (generation === loadGeneration) reviewStore.setError(errorMessage(error));
  }
}

export function moveReviewFile(offset: number): void {
  const ids = orderedFileIds(reviewStore.files);
  if (!ids.length) return;
  const currentId = reviewStore.selectedFileId();
  let currentIndex = ids.indexOf(currentId);
  let nextIndex: number;
  if (currentIndex === -1) nextIndex = 0;
  else nextIndex = Math.min(ids.length - 1, Math.max(0, currentIndex + offset));
  const nextId = ids[nextIndex];
  if (!nextId || nextId === currentId) return;
  const file = reviewStore.files.find((candidate) => candidate.id === nextId);
  if (!file) return;
  reviewStore.setSelectedFileId(nextId);
  if (pendingMoveTimeout !== undefined) window.clearTimeout(pendingMoveTimeout);
  pendingMoveTimeout = window.setTimeout(() => {
    pendingMoveTimeout = undefined;
    void selectReviewFile(nextId);
  }, 150);
}

function buildSource(kind: "working-tree" | "commit", path: string, files: typeof reviewStore.files, commit?: CommitSummary): ReviewSource {
  const additions = files.reduce((sum, file) => sum + file.additions, 0);
  const deletions = files.reduce((sum, file) => sum + file.deletions, 0);
  return {
    id: kind === "commit" ? `commit:${commit?.hash}` : `working-tree:${path}`,
    kind,
    label: kind === "commit" ? `Commit · ${commit?.hash.slice(0, 7)}` : `Working tree · ${repositoryName(path)}`,
    description: kind === "commit" ? `${commit?.author} · ${commit?.authoredDate}` : "Uncommitted repository changes",
    filesChanged: files.length,
    additions,
    deletions,
  };
}

function buildStepSource(path: string, step: StepSummary): ReviewSource {
  return {
    id: `agent-step:${step.id}`,
    kind: "agent-step",
    label: `Step ${step.sequence} · ${repositoryName(path)}`,
    description: `Captured ${new Date(step.createdAt).toLocaleTimeString()} after edit activity`,
    filesChanged: step.filesChanged,
    additions: step.additions,
    deletions: step.deletions,
  };
}

function emptyAdapterSource(kind: "agent-step" | "pull-request", name: string): ReviewSource {
  return { id: `${kind}:empty`, kind, label: kind === "agent-step" ? `Agent steps · ${name}` : `Pull requests · ${name}`, description: kind === "agent-step" ? "No agent steps captured for this repository yet" : "No pull request connected for this repository", filesChanged: 0, additions: 0, deletions: 0 };
}

function emptyCommitSource(name: string): ReviewSource {
  return { id: "commit:empty", kind: "commit", label: `Commits · ${name}`, description: "Repository has no commits", filesChanged: 0, additions: 0, deletions: 0 };
}

function repositoryName(path: string) {
  return path.replace(/[\\/]$/, "").split(/[\\/]/).at(-1) ?? path;
}

function errorMessage(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}
