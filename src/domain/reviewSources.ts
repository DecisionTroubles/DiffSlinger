import type { ReviewSource, SourceKind } from "./review";

export const sourceTabs: Array<{ kind: SourceKind; label: string }> = [
  { kind: "agent-step", label: "Steps" },
  { kind: "commit", label: "Commits" },
  { kind: "pull-request", label: "PRs" },
  { kind: "working-tree", label: "Working tree" },
];

export function cycleSourceKind(current: SourceKind, direction: 1 | -1): SourceKind {
  const index = sourceTabs.findIndex((tab) => tab.kind === current);
  return sourceTabs[(index + direction + sourceTabs.length) % sourceTabs.length].kind;
}

export const emptySource: ReviewSource = {
  id: "no-source",
  kind: "working-tree",
  label: "No repository open",
  description: "Choose a Git repository to review",
  filesChanged: 0,
  additions: 0,
  deletions: 0,
};
