import type { Pocket } from "../../domain/pocket";
import { explainWithCodex } from "../../services/explanation";
import { settingsStore } from "../settings/settingsStore";
import { reviewStore } from "../review/reviewStore";
import { pocketStore } from "./pocketStore";

export async function explainPocket(pocketId: string): Promise<void> {
  const provider = settingsStore.settings().aiProvider;
  if (provider !== "codex") {
    pocketStore.addMessage(pocketId, "assistant", "AI is disabled. Choose Codex CLI in Settings to generate explanations.");
    return;
  }
  const pocket = pocketStore.pockets().find((item) => item.id === pocketId);
  const repositoryPath = pocket?.repositoryPath ?? reviewStore.repositoryPath();
  if (!pocket || !repositoryPath) return;

  const pendingId = pocketStore.addMessage(pocketId, "assistant", "Codex is reading this diff…");
  try {
    const settings = settingsStore.settings();
    const response = await explainWithCodex({
      repositoryPath,
      prompt: buildPrompt(pocket),
      command: settings.codexCommand,
      model: settings.codexModel || undefined,
    });
    pocketStore.updateMessage(pocketId, pendingId, response);
  } catch (error) {
    pocketStore.updateMessage(pocketId, pendingId, `Codex error: ${error instanceof Error ? error.message : String(error)}`);
  }
}

export function askPocket(pocketId: string, question: string): void {
  pocketStore.addMessage(pocketId, "user", question);
  void explainPocket(pocketId);
}

function buildPrompt(pocket: Pocket): string {
  const conversation = pocket.messages
    .slice(-8)
    .map((message) => `${message.role === "user" ? "Developer" : "Codex"}: ${message.content}`)
    .join("\n\n");
  return [
    pocket.scope === "file"
      ? "Explain this file diff for a developer reviewing it. Keep the first response under 350 words."
      : "Explain the selected diff lines for a developer reviewing them. Answer directly and concisely.",
    "Use clean Markdown with short headings, bullets, and fenced code only when useful.",
    "For a file explanation cover: what changed, important behavior flow, risks or edge cases, and test impact. Omit empty sections.",
    "You have read-only repository access. Do not modify files. Use repository context only when needed.",
    `Review source: ${pocket.sourceLabel ?? pocket.sourceId}`,
    `Review source id: ${pocket.sourceId}`,
    `File: ${pocket.filePath ?? reviewStore.files.find((file) => file.id === pocket.anchor.fileId)?.path ?? pocket.anchor.fileId}`,
    pocket.scope === "file" ? "Scope: whole file diff" : `Anchored lines: ${pocket.anchor.startLine}-${pocket.anchor.endLine}`,
    "Diff context:",
    pocket.context ?? "Context unavailable for this older thread.",
    "Conversation:",
    conversation,
  ].join("\n\n");
}
