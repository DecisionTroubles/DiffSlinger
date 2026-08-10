import { createSignal } from "solid-js";
import { defaultSettings, type AppSettings, type HotkeySettings } from "../../domain/settings";

const storageKey = "diffslinger.settings";

function readSettings(): AppSettings {
  try {
    const saved = localStorage.getItem(storageKey);
    return saved ? mergeStoredSettings(JSON.parse(saved) as StoredSettings) : defaultSettings;
  } catch {
    return defaultSettings;
  }
}

type StoredSettings = Partial<Omit<AppSettings, "hotkeys">> & { hotkeys?: Partial<HotkeySettings> };

export function mergeStoredSettings(saved: StoredSettings): AppSettings {
  return {
    ...defaultSettings,
    ...saved,
    hotkeys: { ...defaultSettings.hotkeys, ...saved.hotkeys },
  };
}

const [settings, setSettingsState] = createSignal<AppSettings>(readSettings());

function setSettings(next: AppSettings) {
  setSettingsState(next);
  localStorage.setItem(storageKey, JSON.stringify(next));
}

function resetSettings() {
  setSettings(defaultSettings);
}

export const settingsStore = { settings, setSettings, resetSettings };
