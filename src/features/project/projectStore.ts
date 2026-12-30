import { createSignal } from "solid-js";

const [projectPath, setProjectPath] = createSignal<string | null>(null);

function projectName(path = projectPath()): string {
  if (!path) return "";
  return path.replace(/[\\/]+$/, "").split(/[\\/]/).at(-1) ?? path;
}

export const projectStore = {
  projectPath,
  setProjectPath,
  projectName,
};
