import type { DiffMode } from "./review";

export interface HotkeySettings {
  toggleSidebar: string;
  togglePockets: string;
  explainSelection: string;
  markViewed: string;
  nextFile: string;
  previousFile: string;
}

export interface AppSettings {
  defaultDiffMode: DiffMode;
  contextLines: number;
  neovimCommand: string;
  neovimServerAddress: string;
  aiContextLines: number;
  hotkeys: HotkeySettings;
}

export const defaultSettings: AppSettings = {
  defaultDiffMode: "unified",
  contextLines: 3,
  neovimCommand: "nvim",
  neovimServerAddress: "\\\\.\\pipe\\nvim",
  aiContextLines: 80,
  hotkeys: {
    toggleSidebar: "Mod+B",
    togglePockets: "Mod+Shift+P",
    explainSelection: "E",
    markViewed: "V",
    nextFile: "J",
    previousFile: "K",
  },
};
