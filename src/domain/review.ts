export type SourceKind = "agent-step" | "commit" | "pull-request" | "working-tree";
export type DiffMode = "unified" | "split";
export type DiffRowKind = "context" | "addition" | "deletion" | "hunk" | "metadata";
export type FileStatus = "added" | "modified" | "deleted";

export interface ReviewSource {
  id: string;
  kind: SourceKind;
  base?: string;
  head?: string;
  label: string;
  description: string;
  filesChanged: number;
  additions: number;
  deletions: number;
}

export interface ChangedFile {
  id: string;
  path: string;
  additions: number;
  deletions: number;
  viewed: boolean;
  status: FileStatus;
}

export interface CommitSummary {
  hash: string;
  shortHash: string;
  subject: string;
  body: string;
  author: string;
  authoredDate: string;
  refs: string[];
}

export interface BranchSummary {
  name: string;
  commitHash: string;
  subject: string;
  isCurrent: boolean;
}

export interface GitWorkspaceSummary {
  currentBranch: string;
  headHash: string;
  upstream: string | null;
  upstreamHeadHash: string | null;
  ahead: number;
  behind: number;
  localBranches: BranchSummary[];
  remoteBranches: BranchSummary[];
}

export interface StepSummary {
  id: string;
  sequence: number;
  base: string;
  head: string;
  createdAt: number;
  filesChanged: number;
  additions: number;
  deletions: number;
}

export interface DiffRow {
  id: string;
  kind: DiffRowKind;
  oldLine: number | null;
  newLine: number | null;
  content: string;
  hunkId: string;
}

export interface FileDiff {
  fileId: string;
  rows: DiffRow[];
}
