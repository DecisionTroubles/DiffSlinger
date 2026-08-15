import type { DiffRow, FileStatus } from "../domain/review";

export function initialDiffRowIndex(rows: DiffRow[], status: FileStatus): number {
  if (status === "added") return 0;
  const changed = rows.findIndex((row) => row.kind === "addition" || row.kind === "deletion");
  return changed < 0 ? 0 : changed;
}
