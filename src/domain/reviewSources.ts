import type { ReviewSource, SourceKind } from "./review";

export const sourceTabs: Array<{ kind: SourceKind; label: string }> = [
  { kind: "agent-step", label: "Agent step" },
  { kind: "commit", label: "Commit" },
  { kind: "pull-request", label: "Pull request" },
  { kind: "working-tree", label: "Working tree" },
];

export const emptySource: ReviewSource = {
  id: "no-source",
  kind: "working-tree",
  label: "No repository open",
  description: "Choose a Git repository to review",
  filesChanged: 0,
  additions: 0,
  deletions: 0,
};

