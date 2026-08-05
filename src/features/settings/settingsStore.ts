import { createSignal } from "solid-js";
import { defaultSettings, type AppSettings } from "../../domain/settings";

const storageKey = "diffslinger.settings";

function readSettings(): AppSettings {
  try {
    const saved = localStorage.getItem(storageKey);
    return saved ? { ...defaultSettings, ...JSON.parse(saved) as Partial<AppSettings> } : defaultSettings;
  } catch {
    return defaultSettings;
  }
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

