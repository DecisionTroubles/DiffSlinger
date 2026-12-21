import { invoke } from "@tauri-apps/api/core";
import type { ChangedFile, CommitSummary, GitWorkspaceSummary, SourceKind, StepSummary } from "../domain/review";

interface InspectRepositoryRequest {
  repositoryPath: string;
  sourceKind: SourceKind;
  base?: string;
  head?: string;
  contextLines?: number;
  fullFile?: boolean;
}

export async function inspectRepository(request: InspectRepositoryRequest, changedPaths?: readonly string[]): Promise<ChangedFile[]> {
  return invoke<ChangedFile[]>("inspect_repository", { request, changedPaths });
}

export interface FileDiffPayload {
  previewKind: "patch" | "binary" | "unsupported-encoding" | "too-large" | "encoding-change";
  diff: string;
  oldContent: string | null;
  newContent: string | null;
}

export async function loadFileDiff(request: InspectRepositoryRequest & { filePath: string }): Promise<FileDiffPayload> {
  return invoke<FileDiffPayload>("load_file_diff", { request });
}

export async function listCommits(repositoryPath: string): Promise<CommitSummary[]> {
  return invoke<CommitSummary[]>("list_commits", { repositoryPath });
}

export async function getGitWorkspace(repositoryPath: string): Promise<GitWorkspaceSummary> {
  return invoke<GitWorkspaceSummary>("get_git_workspace", { repositoryPath });
}

export async function switchRepositoryBranch(repositoryPath: string, branch: string): Promise<GitWorkspaceSummary> {
  return invoke<GitWorkspaceSummary>("switch_repository_branch", { repositoryPath, branch });
}

export async function watchRepository(repositoryPath: string): Promise<void> {
  return invoke("watch_repository", { repositoryPath });
}

export async function startRepositoryTracking(repositoryPath: string): Promise<StepSummary[]> {
  return invoke<StepSummary[]>("start_repository_tracking", { repositoryPath });
}

export async function captureRepositoryStep(repositoryPath: string, paths: string[] | null): Promise<StepSummary | null> {
  return invoke<StepSummary | null>("capture_repository_step", { repositoryPath, paths });
}

export async function listRepositorySteps(repositoryPath: string): Promise<StepSummary[]> {
  return invoke<StepSummary[]>("list_repository_steps", { repositoryPath });
}
