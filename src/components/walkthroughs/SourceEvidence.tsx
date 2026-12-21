import { createMemo, For, Show } from "solid-js";
import type { Lesson, LessonFrame } from "./lessons";

export function SourceEvidence(props: { lesson: Lesson; frame: LessonFrame; skipped: boolean }) {
  const line = createMemo(() => {
    const { lines, functionStart } = props.lesson;
    const start = lines.findIndex((text) => text.startsWith(functionStart));
    return lines.findIndex((text, index) => index >= start && text.includes(props.frame.anchor));
  });
  return (
    <aside class="walk-source" aria-label="Source evidence">
      <div class="walk-caption">{props.skipped ? "Diffslinger source · guard skipped in replay" : "Diffslinger source"}</div>
      <code class="walk-path">{props.lesson.path}</code>
      <Show when={line() >= 0} fallback={<p>Source excerpt unavailable in this build.</p>}>
        <div class="walk-code" tabIndex={0} role="region" aria-label="Source excerpt">
          <For each={props.lesson.lines.slice(Math.max(0, line() - 1), line() + 2)}>
            {(text, index) => {
              const number = () => Math.max(0, line() - 1) + index() + 1;
              return <div class="walk-code-line" classList={{ current: number() === line() + 1, skipped: props.skipped && number() === line() + 1 }}>
                <span>{number()}</span><code>{text}</code>
              </div>;
            }}
          </For>
        </div>
      </Show>
      <details class="walk-symbol">
        <summary title={props.frame.definition}>Inspect <code>{props.frame.symbol}</code></summary>
        <p>{props.frame.definition}</p>
      </details>
    </aside>
  );
}
