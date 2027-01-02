import type { Component } from "solid-js";
import { For, onMount, Show } from "solid-js";
import { SettingSection } from "../components/settings/SettingSection";
import { HotkeyInput } from "../components/settings/HotkeyInput";
import { settingsStore } from "../features/settings/settingsStore";
import { updaterStore } from "../features/updater/updaterStore";
import type { DiffHighlightMode, HotkeySettings } from "../domain/settings";

const hotkeyLabels: Record<keyof HotkeySettings, string> = {
  toggleSidebar: "Toggle changes sidebar",
  togglePockets: "Toggle file threads",
  openCommitHistory: "Open Git history",
  openChangeMap: "Open change map",
  explainSelection: "Explain file or selected lines",
  markViewed: "Mark file viewed",
  nextFile: "Next file",
  previousFile: "Previous file",
};

export const SettingsPage: Component = () => {
  onMount(() => {
    void updaterStore.loadCurrentVersion();
  });

  const update = <Key extends keyof ReturnType<typeof settingsStore.settings>>(
    key: Key,
    value: ReturnType<typeof settingsStore.settings>[Key],
  ) => {
    settingsStore.setSettings({ ...settingsStore.settings(), [key]: value });
  };

  const updateSummary = () => {
    const status = updaterStore.status();
    const available = updaterStore.availableUpdate();
    if (status === "checking") return "Checking GitHub Releases…";
    if (status === "downloading") {
      const pct = updaterStore.downloadProgress();
      return pct !== null
        ? `Downloading v${available?.version ?? ""} (${pct}%)…`
        : `Downloading v${available?.version ?? ""}…`;
    }
    if (status === "installing") return "Installing update and restarting…";
    if (status === "available" && available) {
      return `Scope v${available.version} is ready to install.`;
    }
    if (status === "up-to-date") {
      return `Scope v${updaterStore.currentVersion()} is up to date.`;
    }
    if (status === "error") {
      return updaterStore.error() ?? "Could not check for updates.";
    }
    return `Installed version: v${updaterStore.currentVersion()}`;
  };

  const isUpdateBusy = () =>
    updaterStore.status() === "checking" ||
    updaterStore.status() === "downloading" ||
    updaterStore.status() === "installing";

  return (
    <main class="settings-page">
      <header class="settings-intro">
        <h1>Settings</h1>
        <p>Scope stays local and keyboard-first. Changes save immediately.</p>
      </header>

      <SettingSection
        title="Updates"
        description="Signed updates are published on GitHub Releases and installed cleanly in-place."
      >
        <div class="update-card">
          <div class="update-card-top">
            <div>
              <div class="update-version-row">
                <strong>Scope v{updaterStore.currentVersion()}</strong>
                <span class={`update-status-pill ${updaterStore.status()}`}>
                  {updaterStore.status() === "available"
                    ? `v${updaterStore.availableUpdate()?.version} available`
                    : updaterStore.status() === "up-to-date"
                      ? "Up to date"
                      : updaterStore.status() === "checking"
                        ? "Checking…"
                        : updaterStore.status() === "downloading"
                          ? "Downloading…"
                          : updaterStore.status() === "installing"
                            ? "Restarting…"
                            : updaterStore.status() === "error"
                              ? "Check failed"
                              : "Ready"}
                </span>
              </div>
              <p class="update-status-copy">{updateSummary()}</p>
            </div>
            <div class="update-card-actions">
              <button
                type="button"
                class="settings-btn"
                disabled={isUpdateBusy()}
                onClick={() => void updaterStore.checkForUpdates({ silent: false })}
              >
                {updaterStore.status() === "checking" ? "Checking…" : "Check for updates"}
              </button>
              <Show when={updaterStore.availableUpdate()}>
                <button
                  type="button"
                  class="settings-btn primary"
                  disabled={isUpdateBusy()}
                  onClick={() => void updaterStore.installUpdateAndRestart()}
                >
                  {updaterStore.status() === "downloading"
                    ? "Downloading…"
                    : updaterStore.status() === "installing"
                      ? "Restarting…"
                      : "Update & restart"}
                </button>
              </Show>
              <button
                type="button"
                class="settings-btn ghost"
                onClick={() => void updaterStore.openReleasesPage()}
              >
                GitHub Releases ↗
              </button>
            </div>
          </div>

          <Show
            when={
              updaterStore.status() === "downloading" &&
              updaterStore.downloadProgress() !== null
            }
          >
            <div class="update-card-progress" aria-hidden="true">
              <div
                class="update-card-progress-fill"
                style={{ width: `${updaterStore.downloadProgress()}%` }}
              />
            </div>
          </Show>

          <Show when={updaterStore.availableUpdate()?.body?.trim()}>
            {(notes) => (
              <details class="update-notes">
                <summary>Release notes for v{updaterStore.availableUpdate()!.version}</summary>
                <pre>{notes()}</pre>
              </details>
            )}
          </Show>
        </div>

        <label class="setting-row">
          <span>Check for updates automatically when Scope opens</span>
          <input
            type="checkbox"
            checked={settingsStore.settings().autoCheckUpdates}
            onChange={(event) => update("autoCheckUpdates", event.currentTarget.checked)}
          />
        </label>
      </SettingSection>

      <SettingSection title="Diff" description="Choose default layout and reading behavior.">
        <label class="setting-row">
          <span>Default layout</span>
          <select
            value={settingsStore.settings().defaultDiffMode}
            onChange={(event) => update("defaultDiffMode", event.currentTarget.value as "unified" | "split")}
          >
            <option value="unified">Unified</option>
            <option value="split">Split</option>
          </select>
        </label>
        <label class="setting-row">
          <span>Change emphasis</span>
          <select
            value={settingsStore.settings().diffHighlightMode}
            onChange={(event) => update("diffHighlightMode", event.currentTarget.value as DiffHighlightMode)}
          >
            <option value="focused">Focused text</option>
            <option value="filled">Filled lines</option>
          </select>
        </label>
        <label class="setting-row">
          <span>Show complete file</span>
          <input
            type="checkbox"
            checked={settingsStore.settings().showFullFile}
            onChange={(event) => update("showFullFile", event.currentTarget.checked)}
          />
        </label>
        <Show when={!settingsStore.settings().showFullFile}>
          <label class="setting-row">
            <span>Context lines</span>
            <input
              type="number"
              min="0"
              max="20"
              value={settingsStore.settings().contextLines}
              onChange={(event) => update("contextLines", Number(event.currentTarget.value))}
            />
          </label>
        </Show>
        <label class="setting-row">
          <span>Font size</span>
          <input
            type="number"
            min="12"
            max="20"
            value={settingsStore.settings().fontSize}
            onInput={(event) =>
              update("fontSize", Math.min(20, Math.max(12, Number(event.currentTarget.value) || 14)))
            }
          />
        </label>
      </SettingSection>

      <SettingSection title="Neovim" description="Connect to an existing RPC server. Start Neovim with --listen and this address.">
        <label class="setting-row">
          <span>Executable</span>
          <input
            class="wide-input"
            value={settingsStore.settings().neovimCommand}
            onInput={(event) => update("neovimCommand", event.currentTarget.value)}
          />
        </label>
        <label class="setting-row">
          <span>Server address</span>
          <input
            class="wide-input"
            value={settingsStore.settings().neovimServerAddress}
            onInput={(event) => update("neovimServerAddress", event.currentTarget.value)}
          />
        </label>
      </SettingSection>

      <SettingSection title="AI context" description="Limits sent with review questions. AI never blocks review navigation.">
        <label class="setting-row">
          <span>Provider</span>
          <select
            value={settingsStore.settings().aiProvider ?? "none"}
            onChange={(event) => update("aiProvider", event.currentTarget.value as "codex" | "none")}
          >
            <option value="codex">Codex CLI</option>
            <option value="none">Disabled</option>
          </select>
        </label>
        <Show when={settingsStore.settings().aiProvider === "codex"}>
          <label class="setting-row">
            <span>Codex executable</span>
            <input
              class="wide-input"
              value={settingsStore.settings().codexCommand}
              onInput={(event) => update("codexCommand", event.currentTarget.value)}
            />
          </label>
          <label class="setting-row">
            <span>Model override</span>
            <input
              class="wide-input"
              placeholder="Use Codex default"
              value={settingsStore.settings().codexModel}
              onInput={(event) => update("codexModel", event.currentTarget.value)}
            />
          </label>
        </Show>
        <label class="setting-row">
          <span>Maximum neighboring lines</span>
          <input
            type="number"
            min="10"
            max="400"
            value={settingsStore.settings().aiContextLines}
            onChange={(event) => update("aiContextLines", Number(event.currentTarget.value))}
          />
        </label>
      </SettingSection>

      <SettingSection title="Hotkeys" description="Select a shortcut, then press its replacement.">
        <div class="hotkey-list">
          <For each={Object.keys(hotkeyLabels) as Array<keyof HotkeySettings>}>
            {(key) => (
              <HotkeyInput
                label={hotkeyLabels[key]}
                value={settingsStore.settings().hotkeys[key]}
                onChange={(value) => update("hotkeys", { ...settingsStore.settings().hotkeys, [key]: value })}
              />
            )}
          </For>
        </div>
      </SettingSection>

      <button type="button" class="reset-button" onClick={settingsStore.resetSettings}>
        Reset defaults
      </button>
    </main>
  );
};
