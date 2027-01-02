import type { Component } from "solid-js";
import { Show } from "solid-js";
import { updaterStore } from "../../features/updater/updaterStore";

export const UpdateBanner: Component = () => {
  const isBusy = () =>
    updaterStore.status() === "downloading" || updaterStore.status() === "installing";

  const statusText = () => {
    const info = updaterStore.availableUpdate();
    if (!info) return "";
    if (updaterStore.status() === "downloading") {
      const pct = updaterStore.downloadProgress();
      return pct !== null
        ? `Downloading Scope v${info.version} (${pct}%)…`
        : `Downloading Scope v${info.version}…`;
    }
    if (updaterStore.status() === "installing") {
      return `Installing Scope v${info.version} and restarting…`;
    }
    return `Scope v${info.version} is available`;
  };

  return (
    <Show when={updaterStore.shouldShowBanner()}>
      <div class="update-banner" role="status" aria-live="polite">
        <div class="update-banner-copy">
          <span class="update-banner-dot" classList={{ busy: isBusy() }} />
          <strong>{statusText()}</strong>
          <Show when={!isBusy() && updaterStore.availableUpdate()?.currentVersion}>
            <span class="update-banner-meta">
              Current: v{updaterStore.availableUpdate()!.currentVersion}
            </span>
          </Show>
        </div>

        <Show when={updaterStore.status() === "downloading" && updaterStore.downloadProgress() !== null}>
          <div class="update-progress-track" aria-hidden="true">
            <div
              class="update-progress-fill"
              style={{ width: `${updaterStore.downloadProgress()}%` }}
            />
          </div>
        </Show>

        <div class="update-banner-actions">
          <button
            type="button"
            class="update-banner-link"
            onClick={() => void updaterStore.openReleasesPage()}
          >
            Releases ↗
          </button>
          <button
            type="button"
            class="update-banner-primary"
            disabled={isBusy()}
            onClick={() => void updaterStore.installUpdateAndRestart()}
          >
            {updaterStore.status() === "downloading"
              ? "Downloading…"
              : updaterStore.status() === "installing"
                ? "Restarting…"
                : "Update & restart"}
          </button>
          <Show when={!isBusy()}>
            <button
              type="button"
              class="update-banner-dismiss"
              onClick={() => updaterStore.dismissBanner()}
            >
              Later
            </button>
          </Show>
        </div>
      </div>
    </Show>
  );
};
