import type { DiffRow } from "../domain/review";

export interface TextRange {
  start: number;
  end: number;
}

export function buildIntralineRanges(rows: DiffRow[]): Map<string, TextRange[]> {
  const result = new Map<string, TextRange[]>();
  let index = 0;

  while (index < rows.length) {
    if (rows[index].kind !== "deletion" && rows[index].kind !== "addition") {
      index += 1;
      continue;
    }

    const deletions: DiffRow[] = [];
    const additions: DiffRow[] = [];
    while (index < rows.length && rows[index].kind === "deletion") deletions.push(rows[index++]);
    while (index < rows.length && rows[index].kind === "addition") additions.push(rows[index++]);

    const paired = Math.min(deletions.length, additions.length);
    for (let pair = 0; pair < paired; pair += 1) {
      const ranges = changedRanges(deletions[pair].content, additions[pair].content);
      result.set(deletions[pair].id, ranges.old);
      result.set(additions[pair].id, ranges.next);
    }
    for (const row of deletions.slice(paired)) result.set(row.id, visibleContentRange(row.content));
    for (const row of additions.slice(paired)) result.set(row.id, visibleContentRange(row.content));
  }

  return result;
}

function changedRanges(oldText: string, newText: string): { old: TextRange[]; next: TextRange[] } {
  if (oldText.length * newText.length > 120_000) return changedMiddle(oldText, newText);

  const columns = newText.length + 1;
  const table = new Uint16Array((oldText.length + 1) * columns);
  for (let oldIndex = oldText.length - 1; oldIndex >= 0; oldIndex -= 1) {
    for (let newIndex = newText.length - 1; newIndex >= 0; newIndex -= 1) {
      const cell = oldIndex * columns + newIndex;
      table[cell] = oldText[oldIndex] === newText[newIndex]
        ? table[(oldIndex + 1) * columns + newIndex + 1] + 1
        : Math.max(table[(oldIndex + 1) * columns + newIndex], table[cell + 1]);
    }
  }

  const oldChanged = new Array(oldText.length).fill(true) as boolean[];
  const newChanged = new Array(newText.length).fill(true) as boolean[];
  let oldIndex = 0;
  let newIndex = 0;
  while (oldIndex < oldText.length && newIndex < newText.length) {
    if (oldText[oldIndex] === newText[newIndex]) {
      oldChanged[oldIndex++] = false;
      newChanged[newIndex++] = false;
    } else if (table[(oldIndex + 1) * columns + newIndex] >= table[oldIndex * columns + newIndex + 1]) {
      oldIndex += 1;
    } else {
      newIndex += 1;
    }
  }
  return { old: flagsToRanges(oldChanged), next: flagsToRanges(newChanged) };
}

function changedMiddle(oldText: string, newText: string) {
  let prefix = 0;
  while (prefix < oldText.length && prefix < newText.length && oldText[prefix] === newText[prefix]) prefix += 1;
  let suffix = 0;
  while (suffix < oldText.length - prefix && suffix < newText.length - prefix
    && oldText[oldText.length - suffix - 1] === newText[newText.length - suffix - 1]) suffix += 1;
  return {
    old: range(prefix, oldText.length - suffix),
    next: range(prefix, newText.length - suffix),
  };
}

function flagsToRanges(flags: boolean[]): TextRange[] {
  const ranges: TextRange[] = [];
  let start = -1;
  for (let index = 0; index <= flags.length; index += 1) {
    if (flags[index] && start < 0) start = index;
    if (!flags[index] && start >= 0) {
      ranges.push({ start, end: index });
      start = -1;
    }
  }
  return ranges;
}

function visibleContentRange(text: string): TextRange[] {
  const start = text.search(/\S/);
  if (start < 0) return text.length ? [{ start: 0, end: text.length }] : [];
  const trailing = text.match(/\s*$/)?.[0].length ?? 0;
  return [{ start, end: text.length - trailing }];
}

function range(start: number, end: number): TextRange[] {
  return end > start ? [{ start, end }] : [];
}
