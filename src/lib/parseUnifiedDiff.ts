import type { DiffRow, DiffRowKind } from "../domain/review";

const hunkPattern = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/;

export function parseUnifiedDiff(input: string): DiffRow[] {
  const rows: DiffRow[] = [];
  let oldLine = 0;
  let newLine = 0;
  let hunkId = "hunk-0";

  const lines = input.split("\n");
  for (let index = 0; index < lines.length; index += 1) {
    const line = lines[index];
    if ((!line && index === lines.length - 1) || line === "\\ No newline at end of file") continue;
    const hunk = line.match(hunkPattern);
    if (hunk) {
      oldLine = Number(hunk[1]);
      newLine = Number(hunk[2]);
      hunkId = `hunk-${rows.length}`;
      rows.push(createRow(rows.length, "hunk", null, null, line, hunkId));
      continue;
    }

    if (line.startsWith("+++") || line.startsWith("---") || !rows.length) continue;

    if (line.startsWith("+")) {
      rows.push(createRow(rows.length, "addition", null, newLine++, line.slice(1), hunkId));
    } else if (line.startsWith("-")) {
      rows.push(createRow(rows.length, "deletion", oldLine++, null, line.slice(1), hunkId));
    } else {
      const content = line.startsWith(" ") ? line.slice(1) : line;
      rows.push(createRow(rows.length, "context", oldLine++, newLine++, content, hunkId));
    }
  }

  return rows;
}

function createRow(
  index: number,
  kind: DiffRowKind,
  oldLine: number | null,
  newLine: number | null,
  content: string,
  hunkId: string,
): DiffRow {
  return { id: `row-${index}`, kind, oldLine, newLine, content, hunkId };
}
