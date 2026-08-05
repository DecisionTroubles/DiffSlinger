import { batch, createSignal } from "solid-js";
import type { SyntaxLines } from "../../domain/syntax";
import { highlightInWorker } from "./highlightClient";
import { languageForPath } from "./languages";

interface CachedHighlight {
  oldLines: SyntaxLines;
  newLines: SyntaxLines;
}

const [oldLines, setOldLines] = createSignal<SyntaxLines>([]);
const [newLines, setNewLines] = createSignal<SyntaxLines>([]);
const [loading, setLoading] = createSignal(false);
const cache = new Map<string, CachedHighlight>();
let generation = 0;

async function highlight(path: string, oldContent: string | null, newContent: string | null) {
  const currentGeneration = ++generation;
  batch(() => {
    setOldLines([]);
    setNewLines([]);
    setLoading(false);
  });
  const language = languageForPath(path);
  if (!language || (oldContent === null && newContent === null)) return;

  const oldText = oldContent ?? "";
  const newText = newContent ?? "";

  const key = `${language}:${hashText(oldText)}:${hashText(newText)}`;
  const cached = cache.get(key);
  if (cached) {
    setOldLines(cached.oldLines);
    setNewLines(cached.newLines);
    return;
  }

  setLoading(true);
  try {
    const response = await highlightInWorker({ language, oldContent: oldText, newContent: newText });
    if (currentGeneration !== generation || response.error) return;
    const value = { oldLines: response.oldLines, newLines: response.newLines };
    cache.set(key, value);
    trimCache();
    batch(() => {
      setOldLines(value.oldLines);
      setNewLines(value.newLines);
    });
  } catch {
    // Plain text remains visible when a grammar or worker cannot load.
  } finally {
    if (currentGeneration === generation) setLoading(false);
  }
}

function hashText(value: string): string {
  let hash = 2166136261;
  for (let index = 0; index < value.length; index += 1) {
    hash ^= value.charCodeAt(index);
    hash = Math.imul(hash, 16777619);
  }
  return `${value.length}:${(hash >>> 0).toString(36)}`;
}

function trimCache() {
  while (cache.size > 20) cache.delete(cache.keys().next().value as string);
}

export const syntaxStore = { oldLines, newLines, loading, highlight };
