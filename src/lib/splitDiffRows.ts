import type { DiffRow } from "../domain/review";

export interface SplitDiffRow {
  old?: DiffRow;
  next?: DiffRow;
}

export function splitDiffRows(rows: readonly DiffRow[]): SplitDiffRow[] {
  const result: SplitDiffRow[] = [];
  let index = 0;
  while (index < rows.length) {
    const row = rows[index];
    if (row.kind !== "deletion" && row.kind !== "addition") {
      result.push({ old: row, next: row });
      index++;
      continue;
    }
    const firstOld = index;
    while (rows[index]?.kind === "deletion") index++;
    const firstNew = index;
    while (rows[index]?.kind === "addition") index++;
    const count = Math.max(firstNew - firstOld, index - firstNew);
    for (let offset = 0; offset < count; offset++) {
      result.push({
        old: firstOld + offset < firstNew ? rows[firstOld + offset] : undefined,
        next: firstNew + offset < index ? rows[firstNew + offset] : undefined,
      });
    }
  }
  return result;
}
