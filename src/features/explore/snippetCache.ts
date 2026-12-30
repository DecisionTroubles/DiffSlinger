import type { SyntaxToken } from "../../domain/syntax";
import { highlightInWorker } from "../syntax/highlightClient";
import { languageForPath } from "../syntax/languages";
import { getCodeSpan } from "./exploreApi";
import type { CodeSpan } from "./exploreTypes";

export interface CachedSnippet {
  span: CodeSpan;
  tokens: SyntaxToken[][] | null;
}

const MAX_CACHE_ENTRIES = 40;
const cache = new Map<string, CachedSnippet>();

function cacheKey(projectId: number, fileId: number, startLine: number, endLine: number): string {
  return `${projectId}:${fileId}:${startLine}:${endLine}`;
}

export async function loadCodeSnippet(
  projectId: number,
  fileId: number,
  startLine: number,
  endLine: number,
  onHighlighted?: (snippet: CachedSnippet) => void,
): Promise<CachedSnippet> {
  const key = cacheKey(projectId, fileId, startLine, endLine);
  const hit = cache.get(key);
  if (hit) {
    cache.delete(key);
    cache.set(key, hit);
    return hit;
  }

  const span = await getCodeSpan(projectId, fileId, startLine, endLine, 3);
  const entry: CachedSnippet = { span, tokens: null };
  setCache(key, entry);

  const language = languageForPath(span.relPath);
  if (language) {
    void highlightInWorker({
      language,
      oldContent: "",
      newContent: span.content,
    })
      .then((response) => {
        if (response.newLines.length === 0) return;
        const updated: CachedSnippet = { span, tokens: response.newLines };
        setCache(key, updated);
        onHighlighted?.(updated);
      })
      .catch(() => {
        // Plain text remains visible if Shiki cannot tokenize this file.
      });
  }

  return entry;
}

function setCache(key: string, value: CachedSnippet) {
  cache.delete(key);
  cache.set(key, value);
  if (cache.size > MAX_CACHE_ENTRIES) {
    const oldest = cache.keys().next().value;
    if (oldest !== undefined) cache.delete(oldest);
  }
}

export function clearSnippetCache() {
  cache.clear();
}
