import type { RecentRepository } from "../../domain/repository";

export function normalizeRecentRepositories(value: unknown): RecentRepository[] {
  if (!Array.isArray(value)) return [];
  return value
    .filter((item): item is RecentRepository => isRecentRepository(item))
    .sort((left, right) => right.lastOpenedAt - left.lastOpenedAt)
    .slice(0, 12);
}

function isRecentRepository(value: unknown): value is RecentRepository {
  if (!value || typeof value !== "object") return false;
  const candidate = value as Partial<RecentRepository>;
  return typeof candidate.path === "string"
    && candidate.path.length > 0
    && typeof candidate.name === "string"
    && candidate.name.length > 0
    && typeof candidate.lastOpenedAt === "number"
    && Number.isFinite(candidate.lastOpenedAt);
}
