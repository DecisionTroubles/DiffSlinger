import { invoke } from "@tauri-apps/api/core";

function isTauriRuntime(): boolean {
  return "__TAURI_INTERNALS__" in window;
}

export async function openInNeovim(repositoryPath: string, filePath: string, line: number, command: string, serverAddress: string): Promise<void> {
  if (!isTauriRuntime()) {
    console.info("Neovim handoff is available in the Tauri desktop build", { repositoryPath, filePath, line, command, serverAddress });
    return;
  }

  await invoke("open_in_neovim", {
    request: { repositoryPath, filePath, line, command, serverAddress },
  });
}
