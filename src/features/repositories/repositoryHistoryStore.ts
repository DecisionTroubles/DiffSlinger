import { createSignal } from "solid-js";
import type { RecentRepository } from "../../domain/repository";
import { normalizeRecentRepositories } from "./repositoryHistory";

const storageKey = "diffslinger.repositories";

function readRepositories(): RecentRepository[] {
  try {
    const value = JSON.parse(localStorage.getItem(storageKey) ?? "[]") as unknown;
    return normalizeRecentRepositories(value);
  } catch {
    return [];
  }
}

const [repositories, setRepositories] = createSignal(readRepositories());

function remember(path: string) {
  const normalized = path.replace(/[\\/]$/, "");
  const name = normalized.split(/[\\/]/).at(-1) ?? normalized;
  const next = [
    { path: normalized, name, lastOpenedAt: Date.now() },
    ...repositories().filter((item) => item.path.toLowerCase() !== normalized.toLowerCase()),
  ].slice(0, 12);
  persist(next);
}

function remove(path: string) {
  persist(repositories().filter((item) => item.path.toLowerCase() !== path.toLowerCase()));
}

function persist(next: RecentRepository[]) {
  setRepositories(next);
  localStorage.setItem(storageKey, JSON.stringify(next));
}

export const repositoryHistoryStore = { repositories, remember, remove };
