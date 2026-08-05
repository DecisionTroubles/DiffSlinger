import { invoke } from "@tauri-apps/api/core";
import type { ChangedFile, CommitSummary, SourceKind } from "../domain/review";

interface InspectRepositoryRequest {
  repositoryPath: string;
  sourceKind: SourceKind;
  base?: string;
  head?: string;
  contextLines?: number;
}

export async function inspectRepository(request: InspectRepositoryRequest): Promise<ChangedFile[]> {
  return invoke<ChangedFile[]>("inspect_repository", { request });
}

export interface FileDiffPayload {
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
