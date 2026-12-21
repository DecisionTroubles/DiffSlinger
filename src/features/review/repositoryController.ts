import { open } from "@tauri-apps/plugin-dialog";
import { batch } from "solid-js";
import type { CommitSummary, ReviewSource, SourceKind, StepSummary } from "../../domain/review";
import { parseUnifiedDiff } from "../../lib/parseUnifiedDiff";
import { type FileDiffPayload, getGitWorkspace, inspectRepository, listCommits, loadFileDiff, switchRepositoryBranch } from "../../services/repository";
import { repositoryHistoryStore } from "../repositories/repositoryHistoryStore";
import { settingsStore } from "../settings/settingsStore";
import { syntaxStore } from "../syntax/syntaxStore";
import { reviewStore } from "./reviewStore";

let loadGeneration = 0;
const emptyPayload: FileDiffPayload = { previewKind: "patch", diff: "", oldContent: null, newContent: null };

function previewRows(payload: FileDiffPayload) {
  if (payload.previewKind === "patch") return parseUnifiedDiff(payload.diff);
  const messages = {
    binary: "Binary file changed.",
    "unsupported-encoding": "Text preview unavailable for this encoding.",
    "too-large": "This file exceeds the size limit for a decoded text preview.",
    "encoding-change": "There are no differences in the decoded text.",
  };
  return [{ id: "metadata", kind: "metadata" as const, oldLine: null, newLine: null,
    content: messages[payload.previewKind], hunkId: "" }];
}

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
  reviewStore.setLoading(false);
  reviewStore.setError(null);
  reviewStore.setCommits([]);
  reviewStore.clearReview(emptyAdapterSource(kind, repositoryName(repositoryPath)), repositoryPath);
  void syntaxStore.highlight("", null, null);
}

export async function selectCommit(hash: string): Promise<void> {
  const repositoryPath = reviewStore.repositoryPath();
  const commit = reviewStore.commits.find((item) => item.hash === hash);
  if (!repositoryPath || !commit) return;
  await loadSource(repositoryPath, "commit", commit);
}

export async function openCommitHistory(): Promise<void> {
  const repositoryPath = reviewStore.repositoryPath();
  if (!repositoryPath) return;
  if (reviewStore.sourceKind() !== "commit" || reviewStore.commits.length === 0) {
    await selectReviewSource("commit");
  }
  if (repositoryPath === reviewStore.repositoryPath() && reviewStore.sourceKind() === "commit" &&
    !reviewStore.error() && reviewStore.commits.length > 0) reviewStore.setHistoryOpen(true);
}

export async function selectStep(id: string): Promise<void> {
  const repositoryPath = reviewStore.repositoryPath();
  const step = reviewStore.steps.find((item) => item.id === id);
  if (!repositoryPath || !step) return;
  await loadStepData(repositoryPath, step);
}

async function loadStepHistory(repositoryPath: string) {
  const selected = reviewStore.steps.find((item) => item.id === reviewStore.selectedStepId())
    ?? reviewStore.steps.at(-1);
  if (!selected) {
    loadGeneration += 1;
    reviewStore.setLoading(false);
    reviewStore.setError(null);
    reviewStore.clearReview(emptyAdapterSource("agent-step", repositoryName(repositoryPath)), repositoryPath);
    void syntaxStore.highlight("", null, null);
    return;
  }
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
    if (generation !== loadGeneration) return;
    reviewStore.loadReview(buildStepSource(repositoryPath, step), files, [], repositoryPath);
    await loadInitialDiff(request, files[0]?.path, generation);
  } catch (error) {
    if (generation === loadGeneration) reviewStore.setError(errorMessage(error));
  } finally {
    if (generation === loadGeneration) reviewStore.setLoading(false);
  }
}

async function loadCommitHistory(repositoryPath: string, preferHead = false) {
  const generation = ++loadGeneration;
  reviewStore.setLoading(true);
  reviewStore.setError(null);
  try {
    const [commits, workspace] = await Promise.all([listCommits(repositoryPath), getGitWorkspace(repositoryPath)]);
    if (generation !== loadGeneration) return;
    const selected = (!preferHead && commits.find((item) => item.hash === reviewStore.selectedCommitHash())) || commits[0];
    if (!selected) {
      reviewStore.setCommits(commits);
      reviewStore.setGitWorkspace(workspace);
      reviewStore.clearReview(emptyCommitSource(repositoryName(repositoryPath)), repositoryPath);
      return;
    }
    await loadSourceData(repositoryPath, "commit", selected, generation, () => {
      reviewStore.setCommits(commits);
      reviewStore.setGitWorkspace(workspace);
    });
  } catch (error) {
    if (generation === loadGeneration) reviewStore.setError(errorMessage(error));
  } finally {
    if (generation === loadGeneration) reviewStore.setLoading(false);
  }
}

export async function switchBranch(branch: string): Promise<void> {
  const repositoryPath = reviewStore.repositoryPath();
  if (!repositoryPath || branch === reviewStore.gitWorkspace()?.currentBranch) return;
  const generation = ++loadGeneration;
  reviewStore.setLoading(true);
  reviewStore.setError(null);
  try {
    await switchRepositoryBranch(repositoryPath, branch);
    if (generation === loadGeneration) await loadCommitHistory(repositoryPath, true);
  } catch (error) {
    if (generation === loadGeneration) reviewStore.setError(errorMessage(error));
  } finally {
    if (generation === loadGeneration) reviewStore.setLoading(false);
  }
}

async function loadSource(repositoryPath: string, kind: "working-tree" | "commit", commit?: CommitSummary): Promise<boolean> {
  const generation = ++loadGeneration;
  reviewStore.setLoading(true);
  reviewStore.setError(null);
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

async function loadSourceData(repositoryPath: string, kind: "working-tree" | "commit", commit: CommitSummary | undefined, generation: number, applyHistory?: () => void) {
  const request = {
    repositoryPath,
    sourceKind: kind,
    head: commit?.hash,
    contextLines: settingsStore.settings().contextLines,
    fullFile: settingsStore.settings().showFullFile,
  } as const;
  const files = await inspectRepository(request);
  if (generation !== loadGeneration) return;
  const source = buildSource(kind, repositoryPath, files, commit);
  batch(() => {
    reviewStore.loadReview(source, files, [], repositoryPath);
    applyHistory?.();
  });
  await loadInitialDiff(request, files[0]?.path, generation);
}

async function loadInitialDiff(request: Parameters<typeof inspectRepository>[0], filePath: string | undefined, generation: number) {
  void syntaxStore.highlight("", null, null);
  if (!filePath) return;
  const payload = await loadFileDiff({ ...request, filePath });
  if (generation !== loadGeneration) return;
  reviewStore.setRows(previewRows(payload));
  void syntaxStore.highlight(filePath, payload.oldContent, payload.newContent);
}

export async function selectReviewFile(fileId: string): Promise<void> {
  const repositoryPath = reviewStore.repositoryPath();
  const file = reviewStore.files.find((candidate) => candidate.id === fileId);
  if (!repositoryPath || !file) return;
  const generation = ++loadGeneration;
  reviewStore.setSelectedFileId(fileId);
  reviewStore.setRows([]);
  void syntaxStore.highlight("", null, null);

  reviewStore.setLoading(true);
  reviewStore.setError(null);
  try {
    const payload = await loadFileDiff({
      repositoryPath,
      sourceKind: reviewStore.source.kind,
      base: reviewStore.source.base,
      head: reviewStore.source.head,
      contextLines: settingsStore.settings().contextLines,
      fullFile: settingsStore.settings().showFullFile,
      filePath: file.path,
    });
    if (generation !== loadGeneration) return;
    if (reviewStore.sourceKind() === "working-tree" && payload.previewKind === "patch" && !payload.diff.trim()) {
      await refreshWorkingTree(true);
      return;
    }
    reviewStore.setRows(previewRows(payload));
    void syntaxStore.highlight(file.path, payload.oldContent, payload.newContent);
  } catch (error) {
    if (generation === loadGeneration) reviewStore.setError(errorMessage(error));
  } finally {
    if (generation === loadGeneration) reviewStore.setLoading(false);
  }
}

export async function refreshWorkingTree(fromSelection = false, changedPaths: ReadonlySet<string> | null = null): Promise<void> {
  if (reviewStore.sourceKind() !== "working-tree" || (reviewStore.loading() && !fromSelection)) return;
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
    let files = await inspectRepository(request, changedPaths ? [...changedPaths] : undefined);
    if (generation !== loadGeneration) return;
    let selected = files.find((file) => file.id === reviewStore.selectedFileId()) ?? files[0];
    const previous = reviewStore.selectedFile();
    const selectedPath = selected?.path;
    if (changedPaths && selected && previous?.id === selected.id && previous.status === selected.status &&
      previous.additions === selected.additions && previous.deletions === selected.deletions &&
      reviewStore.rows.length && !reviewStore.error() &&
      !Array.from(changedPaths).some(path => path === selectedPath || selectedPath?.startsWith(path + "/"))) {
      reviewStore.refreshReview(buildSource("working-tree", repositoryPath, files), files, undefined, repositoryPath);
      return;
    }
    let payload = selected
      ? await loadFileDiff({ ...request, filePath: selected.path })
      : emptyPayload;
    if (selected && payload.previewKind === "patch" && !payload.diff.trim()) {
      files = await inspectRepository(request);
      selected = files.find((file) => file.id === reviewStore.selectedFileId()) ?? files[0];
      payload = selected
        ? await loadFileDiff({ ...request, filePath: selected.path })
        : emptyPayload;
    }
    if (generation !== loadGeneration) return;
    reviewStore.setError(null);
    reviewStore.refreshReview(buildSource("working-tree", repositoryPath, files), files, previewRows(payload), repositoryPath);
    void syntaxStore.highlight(selected?.path ?? "", payload.oldContent, payload.newContent);
  } catch (error) {
    if (generation === loadGeneration) reviewStore.setError(errorMessage(error));
  } finally {
    if (generation === loadGeneration) reviewStore.setLoading(false);
  }
}

export async function moveReviewFile(offset: number): Promise<void> {
  const current = reviewStore.files.findIndex((file) => file.id === reviewStore.selectedFileId());
  const next = Math.min(reviewStore.files.length - 1, Math.max(0, current + offset));
  const file = reviewStore.files[next];
  if (file) await selectReviewFile(file.id);
}

function buildSource(kind: "working-tree" | "commit", path: string, files: typeof reviewStore.files, commit?: CommitSummary): ReviewSource {
  const additions = files.reduce((sum, file) => sum + file.additions, 0);
  const deletions = files.reduce((sum, file) => sum + file.deletions, 0);
  return {
    id: kind === "commit" ? `commit:${commit?.hash}` : `working-tree:${path}`,
    kind,
    head: commit?.hash,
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
    base: step.base,
    head: step.head,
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
