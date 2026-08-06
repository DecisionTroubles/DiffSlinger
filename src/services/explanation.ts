import { invoke } from "@tauri-apps/api/core";

export interface CodexExplanationRequest {
  repositoryPath: string;
  prompt: string;
  command: string;
  model?: string;
}

export async function explainWithCodex(request: CodexExplanationRequest): Promise<string> {
  if (!("__TAURI_INTERNALS__" in window)) {
    throw new Error("Codex explanations are available in desktop build.");
  }
  return invoke<string>("explain_with_codex", { request });
}
