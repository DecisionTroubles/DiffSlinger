import { open } from "@tauri-apps/plugin-dialog";
import { parseUnifiedDiff } from "../../lib/parseUnifiedDiff";
import { inspectRepository, loadFileDiff } from "../../services/repository";
import { reviewStore } from "./reviewStore";
import { settingsStore } from "../settings/settingsStore";
import { syntaxStore } from "../syntax/syntaxStore";

let loadGeneration = 0;

export async function chooseRepository(): Promise<void> {
  if (!("__TAURI_INTERNALS__" in window)) {
    reviewStore.setError("Repository picker is available in the desktop build.");
    return;
  }

  const selected = await open({ directory: true, multiple: false, title: "Open Git repository" });
  if (typeof selected === "string") await openRepository(selected);
}

export async function openRepository(repositoryPath: string): Promise<void> {
  const generation = ++loadGeneration;
  reviewStore.setLoading(true);
  reviewStore.setError(null);
  try {
    const request = { repositoryPath, sourceKind: "working-tree" as const, contextLines: settingsStore.settings().contextLines };
    const files = await inspectRepository(request);
    const firstPayload = files[0]
      ? await loadFileDiff({ ...request, filePath: files[0].path })
      : { diff: "", oldContent: "", newContent: "" };
    if (generation !== loadGeneration) return;
    const additions = files.reduce((sum, file) => sum + file.additions, 0);
    const deletions = files.reduce((sum, file) => sum + file.deletions, 0);
    const repositoryName = repositoryPath.replace(/[\\/]$/, "").split(/[\\/]/).at(-1) ?? repositoryPath;
    reviewStore.loadReview(
      {
        id: `working-tree:${repositoryPath}`,
        kind: "working-tree",
        label: `Working tree · ${repositoryName}`,
        description: files.length ? "Uncommitted repository changes" : "Working tree is clean",
        filesChanged: files.length,
        additions,
        deletions,
      },
      files,
      parseUnifiedDiff(firstPayload.diff),
      repositoryPath,
    );
    void syntaxStore.highlight(files[0]?.path ?? "", firstPayload.oldContent, firstPayload.newContent);
  } catch (error) {
    if (generation === loadGeneration) reviewStore.setError(error instanceof Error ? error.message : String(error));
  } finally {
    if (generation === loadGeneration) reviewStore.setLoading(false);
  }
}

export async function selectReviewFile(fileId: string): Promise<void> {
  const generation = ++loadGeneration;
  reviewStore.setSelectedFileId(fileId);
  reviewStore.setRows([]);
  void syntaxStore.highlight("", null, null);
  const repositoryPath = reviewStore.repositoryPath();
  const file = reviewStore.files.find((candidate) => candidate.id === fileId);
  if (!repositoryPath || !file) return;

  reviewStore.setLoading(true);
  try {
    const payload = await loadFileDiff({ repositoryPath, sourceKind: reviewStore.sourceKind(), contextLines: settingsStore.settings().contextLines, filePath: file.path });
    if (generation !== loadGeneration) return;
    reviewStore.setRows(parseUnifiedDiff(payload.diff));
    void syntaxStore.highlight(file.path, payload.oldContent, payload.newContent);
  } catch (error) {
    if (generation === loadGeneration) reviewStore.setError(error instanceof Error ? error.message : String(error));
  } finally {
    if (generation === loadGeneration) reviewStore.setLoading(false);
  }
}

export async function moveReviewFile(offset: number): Promise<void> {
  const current = reviewStore.files.findIndex((file) => file.id === reviewStore.selectedFileId());
  const next = Math.min(reviewStore.files.length - 1, Math.max(0, current + offset));
  const file = reviewStore.files[next];
  if (file) await selectReviewFile(file.id);
}
