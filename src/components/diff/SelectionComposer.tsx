import type { Component } from "solid-js";
import { createSignal } from "solid-js";

export const SelectionComposer: Component<{
  lineLabel: string;
  onCancel: () => void;
  onSubmit: (question: string) => void;
}> = (props) => {
  const [question, setQuestion] = createSignal("");

  function submit(event: SubmitEvent) {
    event.preventDefault();
    const value = question().trim();
    if (value) props.onSubmit(value);
  }

  return (
    <form class="selection-composer" onSubmit={submit}>
      <span class="selection-label">{props.lineLabel}</span>
      <input
        autofocus
        value={question()}
        onInput={(event) => setQuestion(event.currentTarget.value)}
        placeholder="Ask about selected lines…"
        aria-label="Question about selected lines"
      />
      <span class="composer-hint">Enter to save pocket</span>
      <button type="button" class="text-button" onClick={props.onCancel}>Cancel</button>
      <button type="submit" class="primary-button" disabled={!question().trim()}>Ask</button>
    </form>
  );
};

