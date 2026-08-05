import type { Component } from "solid-js";
import { createSignal } from "solid-js";

export const HotkeyInput: Component<{
  label: string;
  value: string;
  onChange: (value: string) => void;
}> = (props) => {
  const [recording, setRecording] = createSignal(false);

  function capture(event: KeyboardEvent) {
    event.preventDefault();
    const target = event.currentTarget as HTMLButtonElement;
    const keys: string[] = [];
    if (event.ctrlKey || event.metaKey) keys.push("Mod");
    if (event.shiftKey) keys.push("Shift");
    if (event.altKey) keys.push("Alt");
    if (!["Control", "Meta", "Shift", "Alt"].includes(event.key)) keys.push(event.key.length === 1 ? event.key.toUpperCase() : event.key);
    if (keys.length && !["Mod", "Shift", "Alt"].includes(keys.at(-1) ?? "")) {
      props.onChange(keys.join("+"));
      setRecording(false);
      target.blur();
    }
  }

  return (
    <label class="hotkey-row">
      <span>{props.label}</span>
      <button
        type="button"
        classList={{ recording: recording() }}
        onClick={() => setRecording(true)}
        onBlur={() => setRecording(false)}
        onKeyDown={capture}
      >
        {recording() ? "Press shortcut…" : props.value}
      </button>
    </label>
  );
};
