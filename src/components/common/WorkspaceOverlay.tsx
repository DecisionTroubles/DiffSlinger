import type { Component, JSX } from "solid-js";
import { onCleanup, onMount } from "solid-js";

interface WorkspaceOverlayProps {
  label: string;
  class?: string;
  onClose: () => void;
  children: JSX.Element;
}

export const WorkspaceOverlay: Component<WorkspaceOverlayProps> = (props) => {
  onMount(() => {
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape") props.onClose();
    };
    window.addEventListener("keydown", closeOnEscape);
    onCleanup(() => window.removeEventListener("keydown", closeOnEscape));
  });

  return (
    <div class="workspace-overlay" role="presentation" onMouseDown={(event) => {
      if (event.target === event.currentTarget) props.onClose();
    }}>
      <section class={`workspace-surface ${props.class ?? ""}`} role="dialog" aria-modal="true" aria-label={props.label}>
        {props.children}
      </section>
    </div>
  );
};
