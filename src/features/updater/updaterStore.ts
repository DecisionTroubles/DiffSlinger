import { createSignal } from "solid-js";
import { getVersion } from "@tauri-apps/api/app";
import { openUrl } from "@tauri-apps/plugin-opener";
import { relaunch } from "@tauri-apps/plugin-process";
import { check, type DownloadEvent, type Update } from "@tauri-apps/plugin-updater";

export const RELEASES_URL = "https://github.com/DecisionTroubles/Scope/releases";

export type UpdateStatus =
  | "idle"
  | "checking"
  | "available"
  | "up-to-date"
  | "downloading"
  | "installing"
  | "error";

export interface AvailableUpdateInfo {
  version: string;
  currentVersion: string;
  date?: string;
  body?: string;
}

export interface UpdaterHandle {
  version: string;
  currentVersion: string;
  date?: string;
  body?: string;
  downloadAndInstall: (onEvent?: (event: DownloadEvent) => void) => Promise<void>;
  close: () => Promise<void>;
}

export interface UpdaterRuntime {
  isDesktop: () => boolean;
  getVersion: () => Promise<string>;
  check: () => Promise<UpdaterHandle | null>;
  relaunch: () => Promise<void>;
  openReleases: (url: string) => Promise<void>;
}

const defaultRuntime: UpdaterRuntime = {
  isDesktop: () => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window,
  getVersion: () => getVersion(),
  check: async () => (await check()) as Update | null,
  relaunch: () => relaunch(),
  openReleases: async (url: string) => {
    if (typeof window !== "undefined" && "__TAURI_INTERNALS__" in window) {
      await openUrl(url);
    } else if (typeof window !== "undefined") {
      window.open(url, "_blank", "noopener,noreferrer");
    }
  },
};

function formatUpdaterError(err: unknown): string {
  const raw = err instanceof Error ? err.message : String(err);
  if (/404|not found|release/i.test(raw)) {
    return "No published update manifest was found on GitHub Releases yet.";
  }
  if (/network|dns|connect|timed out|failed to fetch/i.test(raw)) {
    return "Could not reach GitHub Releases. Check your internet connection and try again.";
  }
  return raw || "Unable to check for updates.";
}

export function createUpdaterStore(runtime: UpdaterRuntime = defaultRuntime) {
  const [currentVersion, setCurrentVersion] = createSignal<string>("0.1.0");
  const [status, setStatus] = createSignal<UpdateStatus>("idle");
  const [availableUpdate, setAvailableUpdate] = createSignal<AvailableUpdateInfo | null>(null);
  const [downloadedBytes, setDownloadedBytes] = createSignal(0);
  const [totalBytes, setTotalBytes] = createSignal<number | null>(null);
  const [lastCheckedAt, setLastCheckedAt] = createSignal<number | null>(null);
  const [error, setError] = createSignal<string | null>(null);
  const [dismissedVersion, setDismissedVersion] = createSignal<string | null>(null);

  let activeHandle: UpdaterHandle | null = null;
  let versionLoaded = false;

  async function loadCurrentVersion(): Promise<string> {
    if (versionLoaded || !runtime.isDesktop()) {
      return currentVersion();
    }
    try {
      const version = await runtime.getVersion();
      if (version) {
        setCurrentVersion(version);
        versionLoaded = true;
      }
    } catch {
      // Keep fallback version
    }
    return currentVersion();
  }

  async function releaseActiveHandle() {
    if (!activeHandle) return;
    const prev = activeHandle;
    activeHandle = null;
    try {
      await prev.close();
    } catch {
      // Ignore cleanup errors
    }
  }

  async function checkForUpdates(options?: { silent?: boolean }): Promise<AvailableUpdateInfo | null> {
    const silent = options?.silent ?? false;
    const current = status();
    if (current === "checking" || current === "downloading" || current === "installing") {
      return availableUpdate();
    }

    if (!runtime.isDesktop()) {
      if (!silent) {
        setStatus("error");
        setError("In-app updates require the installed Scope desktop app.");
      }
      return null;
    }

    await loadCurrentVersion();
    setStatus("checking");
    if (!silent) setError(null);

    try {
      const update = await runtime.check();
      setLastCheckedAt(Date.now());
      await releaseActiveHandle();

      if (update) {
        activeHandle = update;
        const info: AvailableUpdateInfo = {
          version: update.version,
          currentVersion: update.currentVersion || currentVersion(),
          date: update.date,
          body: update.body,
        };
        setAvailableUpdate(info);
        setStatus("available");
        setError(null);
        return info;
      }

      setAvailableUpdate(null);
      setStatus("up-to-date");
      setError(null);
      return null;
    } catch (err) {
      if (silent) {
        // Keep auto-checks quiet when offline or before a release exists
        setStatus(availableUpdate() ? "available" : "idle");
        return null;
      }
      setStatus("error");
      setError(formatUpdaterError(err));
      return null;
    }
  }

  async function installUpdateAndRestart(): Promise<void> {
    if (!activeHandle) {
      const found = await checkForUpdates({ silent: false });
      if (!found || !activeHandle) return;
    }

    const handle = activeHandle;
    if (!handle) return;

    setStatus("downloading");
    setError(null);
    setDownloadedBytes(0);
    setTotalBytes(null);

    try {
      await handle.downloadAndInstall((event) => {
        if (event.event === "Started") {
          setTotalBytes(event.data.contentLength ?? null);
        } else if (event.event === "Progress") {
          setDownloadedBytes((prev) => prev + event.data.chunkLength);
        } else if (event.event === "Finished") {
          setStatus("installing");
        }
      });

      setStatus("installing");
      await runtime.relaunch();
    } catch (err) {
      setStatus("error");
      setError(formatUpdaterError(err));
    }
  }

  function dismissBanner() {
    const info = availableUpdate();
    if (info) {
      setDismissedVersion(info.version);
    }
  }

  async function openReleasesPage() {
    try {
      await runtime.openReleases(RELEASES_URL);
    } catch (err) {
      setError(formatUpdaterError(err));
    }
  }

  function downloadProgress(): number | null {
    const total = totalBytes();
    if (!total || total <= 0) return null;
    return Math.min(100, Math.round((downloadedBytes() / total) * 100));
  }

  function shouldShowBanner(): boolean {
    const info = availableUpdate();
    if (!info) return false;
    const current = status();
    if (current === "downloading" || current === "installing") return true;
    return dismissedVersion() !== info.version;
  }

  function scheduleAutoCheckWhenVisible(
    shouldRun: () => boolean,
    delayMs = 1500,
  ): () => void {
    if (!runtime.isDesktop() || typeof document === "undefined") {
      return () => {};
    }

    let triggered = false;
    let timer: ReturnType<typeof setTimeout> | undefined;

    const triggerOnce = () => {
      if (triggered || document.visibilityState !== "visible") return;
      triggered = true;
      document.removeEventListener("visibilitychange", onVisible);
      window.removeEventListener("focus", onVisible);

      timer = setTimeout(() => {
        if (shouldRun()) {
          void checkForUpdates({ silent: true });
        }
      }, delayMs);
    };

    const onVisible = () => triggerOnce();

    if (document.visibilityState === "visible") {
      triggerOnce();
    } else {
      document.addEventListener("visibilitychange", onVisible);
      window.addEventListener("focus", onVisible);
    }

    return () => {
      triggered = true;
      if (timer !== undefined) clearTimeout(timer);
      document.removeEventListener("visibilitychange", onVisible);
      window.removeEventListener("focus", onVisible);
    };
  }

  return {
    currentVersion,
    status,
    availableUpdate,
    downloadedBytes,
    totalBytes,
    lastCheckedAt,
    error,
    dismissedVersion,
    downloadProgress,
    shouldShowBanner,
    loadCurrentVersion,
    checkForUpdates,
    installUpdateAndRestart,
    dismissBanner,
    openReleasesPage,
    scheduleAutoCheckWhenVisible,
  };
}

export const updaterStore = createUpdaterStore();
