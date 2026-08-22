import type { ChangedFile, FileStatus } from "../domain/review";

export interface FileGroupStats {
  files: number;
  additions: number;
  deletions: number;
}

export interface FileGroupNode {
  name: string;
  path: string;
  children: FileGroupNode[];
  files: ChangedFile[];
  stats: FileGroupStats;
}

const ROOT_NAME = "(root)";

function emptyStats(): FileGroupStats {
  return { files: 0, additions: 0, deletions: 0 };
}

function addStats(target: FileGroupStats, file: Pick<ChangedFile, "additions" | "deletions">): void {
  target.files += 1;
  target.additions += file.additions;
  target.deletions += file.deletions;
}

export function buildFileGroups(paths: string[], files: readonly ChangedFile[]): FileGroupNode[] {
  const byPath = new Map(files.map((file) => [file.path, file]));
  const root: FileGroupNode = { name: ROOT_NAME, path: "", children: [], files: [], stats: emptyStats() };

  for (const rawPath of paths) {
    const file = byPath.get(rawPath);
    if (!file) continue;
    const segments = rawPath.split(/[\\/]/).filter(Boolean);
    let node = root;
    for (let index = 0; index < segments.length - 1; index += 1) {
      const name = segments[index];
      let child = node.children.find((candidate) => candidate.name === name);
      if (!child) {
        child = { name, path: segments.slice(0, index + 1).join("/"), children: [], files: [], stats: emptyStats() };
        node.children.push(child);
      }
      node = child;
    }
    node.files.push(file);
  }

  rollup(root);
  collapseChains(root);

  const groups = [...root.children, ...rootFilesAsNodes(root)];
  return sortNodes(groups);
}

function rollup(node: FileGroupNode): FileGroupStats {
  for (const child of node.children) {
    const childStats = rollup(child);
    node.stats.files += childStats.files;
    node.stats.additions += childStats.additions;
    node.stats.deletions += childStats.deletions;
  }
  for (const file of node.files) addStats(node.stats, file);
  return { ...node.stats };
}

function collapseChains(node: FileGroupNode): void {
  for (const child of node.children) collapseChains(child);
  while (node.children.length === 1 && node.files.length === 0 && node.name !== ROOT_NAME) {
    const only = node.children[0];
    node.name = `${node.name}/${only.name}`;
    node.path = only.path;
    node.children = only.children;
    node.files = only.files;
  }
}

function rootFilesAsNodes(root: FileGroupNode): FileGroupNode[] {
  if (!root.files.length) return [];
  const stats = emptyStats();
  for (const entry of root.files) addStats(stats, entry);
  return [{ name: ROOT_NAME, path: "", children: [], files: root.files, stats }];
}

function sortNodes(nodes: FileGroupNode[]): FileGroupNode[] {
  nodes.sort((left, right) => left.name.localeCompare(right.name));
  for (const node of nodes) {
    node.children = sortNodes(node.children);
    node.files.sort((left, right) => left.path.localeCompare(right.path));
  }
  return nodes;
}

export function orderedFileIds(files: readonly ChangedFile[]): string[] {
  const out: string[] = [];
  const walk = (node: FileGroupNode) => {
    for (const child of node.children) walk(child);
    for (const file of node.files) out.push(file.id);
  };
  for (const group of buildFileGroups(files.map((file) => file.path), files)) walk(group);
  return out;
}

export interface FileTile {
  file: ChangedFile;
  churn: number;
  ratio: number;
  status: FileStatus;
}

export function fileTile(file: ChangedFile): FileTile {
  return {
    file,
    churn: file.additions + file.deletions,
    ratio: file.additions + file.deletions === 0 ? 0.5 : file.additions / (file.additions + file.deletions),
    status: file.status,
  };
}
