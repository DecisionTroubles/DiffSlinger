import type { DiffRow, DiffRowKind } from "../domain/review";

const hunkPattern = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/;

export function parseUnifiedDiff(input: string): DiffRow[] {
  const rows: DiffRow[] = [];
  let oldLine = 0;
  let newLine = 0;
  let hunkId = "hunk-0";

  let inHunk = false;
  const metadata: string[] = [];
  for (const line of input.split(/\r?\n/)) {
    const hunk = line.match(hunkPattern);
    if (hunk) {
      inHunk = true;
      oldLine = Number(hunk[1]);
      newLine = Number(hunk[2]);
      hunkId = `hunk-${rows.length}`;
      rows.push(createRow(rows.length, "hunk", null, null, line, hunkId));
      continue;
    }

    if (line.startsWith("diff --git ")) inHunk = false;
    if (!inHunk) {
      if (/^(?:Binary files? |(?:old|new|deleted file|new file) mode |rename (?:from|to) |Text preview unavailable)/.test(line)) {
        metadata.push(line);
      }
      continue;
    }

    if (line.startsWith("+")) {
      rows.push(createRow(rows.length, "addition", null, newLine++, line.slice(1), hunkId));
    } else if (line.startsWith("-")) {
      rows.push(createRow(rows.length, "deletion", oldLine++, null, line.slice(1), hunkId));
    } else if (line.startsWith(" ")) {
      rows.push(createRow(rows.length, "context", oldLine++, newLine++, line.slice(1), hunkId));
    }
  }

  return rows.length ? rows : metadata.map((line, index) => createRow(index, "metadata", null, null, line, hunkId));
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
