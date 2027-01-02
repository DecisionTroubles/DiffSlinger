import type { SyntaxToken } from "../domain/syntax";
import type { InlineCallSite } from "../features/explore/exploreTypes";

export interface LinkedCodeSegment {
  text: string;
  color?: string;
  call?: InlineCallSite;
}

/**
 * Splits syntax tokens (or plain line text) so resolved project call identifiers
 * become directly clickable in-text without adding floating chips to code lines.
 */
export function linkLineTokens(
  lineText: string,
  tokens: readonly SyntaxToken[] | undefined,
  calls: readonly InlineCallSite[],
): LinkedCodeSegment[] {
  const base: LinkedCodeSegment[] =
    tokens && tokens.length > 0
      ? tokens.map((t) => ({ text: t.content, color: t.color }))
      : [{ text: lineText || " " }];

  if (calls.length === 0) return base;

  const lookup = new Map<string, InlineCallSite>();
  for (const call of calls) {
    if (call.targetLabel) lookup.set(call.targetLabel, call);
    if (call.targetName && !lookup.has(call.targetName)) lookup.set(call.targetName, call);
  }
  const needles = [...lookup.keys()].sort((a, b) => b.length - a.length);
  if (needles.length === 0) return base;

  const out: LinkedCodeSegment[] = [];
  for (const seg of base) {
    const pieces = splitSegmentByIdentifiers(seg.text, seg.color, needles, lookup);
    out.push(...pieces);
  }
  return out;
}

function splitSegmentByIdentifiers(
  text: string,
  color: string | undefined,
  needles: readonly string[],
  lookup: Map<string, InlineCallSite>,
): LinkedCodeSegment[] {
  const out: LinkedCodeSegment[] = [];
  let cursor = 0;

  while (cursor < text.length) {
    let bestIdx = -1;
    let bestNeedle = "";

    for (const needle of needles) {
      let from = cursor;
      while (from < text.length) {
        const idx = text.indexOf(needle, from);
        if (idx === -1) break;
        if (isWordBoundary(text, idx, needle.length)) {
          if (bestIdx === -1 || idx < bestIdx || (idx === bestIdx && needle.length > bestNeedle.length)) {
            bestIdx = idx;
            bestNeedle = needle;
          }
          break;
        }
        from = idx + 1;
      }
    }

    if (bestIdx === -1) {
      out.push({ text: text.slice(cursor), color });
      break;
    }

    if (bestIdx > cursor) {
      out.push({ text: text.slice(cursor, bestIdx), color });
    }
    out.push({
      text: text.slice(bestIdx, bestIdx + bestNeedle.length),
      color,
      call: lookup.get(bestNeedle),
    });
    cursor = bestIdx + bestNeedle.length;
  }

  return out;
}

function isWordBoundary(text: string, start: number, len: number): boolean {
  const before = start > 0 ? text[start - 1] : "";
  const after = start + len < text.length ? text[start + len] : "";
  const isIdent = (ch: string) => ch !== "" && /[A-Za-z0-9_$]/.test(ch);
  return !isIdent(before) && !isIdent(after);
}
