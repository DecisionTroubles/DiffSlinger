import type { DiffMode } from "./review";

export type AiProvider = "codex" | "none" | null;
export type DiffHighlightMode = "focused" | "filled";

export interface HotkeySettings {
  toggleSidebar: string;
  togglePockets: string;
  openCommitHistory: string;
  openChangeMap: string;
  explainSelection: string;
  markViewed: string;
  nextFile: string;
  previousFile: string;
}

export interface AppSettings {
  defaultDiffMode: DiffMode;
  diffHighlightMode: DiffHighlightMode;
  showFullFile: boolean;
  contextLines: number;
  fontSize: number;
  neovimCommand: string;
  neovimServerAddress: string;
  aiContextLines: number;
  aiProvider: AiProvider;
  codexCommand: string;
  codexModel: string;
  autoCheckUpdates: boolean;
  hotkeys: HotkeySettings;
}

export const defaultSettings: AppSettings = {
  defaultDiffMode: "unified",
  diffHighlightMode: "focused",
  showFullFile: true,
  contextLines: 3,
  fontSize: 14,
  neovimCommand: "nvim",
  neovimServerAddress: "\\\\.\\pipe\\nvim",
  aiContextLines: 80,
  aiProvider: null,
  codexCommand: "codex",
  codexModel: "gpt-5.4",
  autoCheckUpdates: true,
  hotkeys: {
    toggleSidebar: "Mod+B",
    togglePockets: "Mod+Shift+P",
    openCommitHistory: "Shift+C",
    openChangeMap: "Shift+M",
    explainSelection: "E",
    markViewed: "V",
    nextFile: "J",
    previousFile: "K",
  },
};
