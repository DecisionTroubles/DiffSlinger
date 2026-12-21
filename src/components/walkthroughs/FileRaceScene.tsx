import { Show } from "solid-js";

interface FileRaceProps {
  step: number;
  guarded: boolean;
  awaitingDecision?: boolean;
  onSelectLayout: () => void;
}

export function FileRaceScene(props: FileRaceProps) {
  const lateOverwrite = () => props.step === 2 && !props.guarded;
  return (
    <section class="walk-scene" aria-label="Simulated file review">
      <header class="walk-scene-head"><strong>Review window</strong><span>File selection</span></header>
      <div class="walk-review">
        <div class="walk-files">
          <div class="walk-caption">Changes</div>
          <div class="walk-file" classList={{ selected: props.step === 0 }}><code>theme.ts</code></div>
          <button type="button" class="walk-file" classList={{ selected: props.step > 0 }}
            disabled={props.step > 0} onClick={props.onSelectLayout}><code>layout.ts</code></button>
        </div>
        <div class="walk-preview">
          <div class="walk-preview-head"><code>{props.step ? "layout.ts" : "theme.ts"}</code><span>Patch</span></div>
          <Show when={props.step > 0} fallback={<div class="walk-wait">Waiting for theme.ts…</div>}>
            <div class="walk-hunk deletion"><span>−</span><code>{lateOverwrite() ? 'const tone = "slate";' : "const columns = 2;"}</code></div>
            <div class="walk-hunk addition"><span>+</span><code>{lateOverwrite() ? 'const tone = "mint";' : "const columns = 3;"}</code></div>
          </Show>
        </div>
      </div>
      <ul class="walk-requests" aria-label="File requests">
        <li><code>01 · theme.ts</code><span classList={{ "walk-warn": props.step === 2 }}>
          {props.step < 2 ? "In flight" : props.awaitingDecision ? "Patch arrived" : props.guarded ? "Discarded · 1 ≠ 2" : "Applied to layout.ts"}
        </span></li>
        <li><code>02 · layout.ts</code><span classList={{ "walk-ok": props.step > 0 && !lateOverwrite(), "walk-warn": lateOverwrite() }}>
          {props.step === 0 ? "Not requested" : lateOverwrite() ? "Overwritten" : "Displayed"}
        </span></li>
      </ul>
    </section>
  );
}
