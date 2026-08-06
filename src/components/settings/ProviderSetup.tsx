import type { Component } from "solid-js";
import { settingsStore } from "../../features/settings/settingsStore";

export const ProviderSetup: Component = () => {
  const choose = (provider: "codex" | "none") => settingsStore.setSettings({ ...settingsStore.settings(), aiProvider: provider });
  return (
    <div class="provider-overlay">
      <section class="provider-dialog" role="dialog" aria-modal="true" aria-labelledby="provider-title">
        <span class="eyebrow">First run</span>
        <h1 id="provider-title">Choose explanation provider</h1>
        <p>Questions stay anchored to selected diff lines. Provider can be changed later in Settings.</p>
        <button type="button" class="provider-option" onClick={() => choose("codex")}>
          <strong>Codex CLI</strong>
          <span>Use local signed-in Codex with read-only repository access.</span>
        </button>
        <button type="button" class="provider-skip" onClick={() => choose("none")}>Continue without AI</button>
      </section>
    </div>
  );
};
