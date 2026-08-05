import type { Component, JSX } from "solid-js";

export const SettingSection: Component<{ title: string; description: string; children: JSX.Element }> = (props) => (
  <section class="setting-section">
    <div class="setting-copy"><h2>{props.title}</h2><p>{props.description}</p></div>
    <div class="setting-controls">{props.children}</div>
  </section>
);
