export function CheckpointScene(props: { step: number }) {
  return (
    <section class="walk-scene" aria-label="Simulated Git checkpoint">
      <header class="walk-scene-head"><strong>theme.ts</strong><span>Working copy and indexes</span></header>
      <div class="walk-copy"><span>Working copy</span><code>tone = <b>"violet"</b></code></div>
      <div class="walk-indexes">
        <div class="walk-index">
          <div class="walk-caption">Your Git index</div>
          <code class="walk-version">"mint"</code>
          <span>Staged for your next commit</span>
        </div>
        <div class="walk-index private">
          <div class="walk-caption">Diffslinger’s private index</div>
          <code class="walk-version">{props.step === 0 ? '"slate"' : '"violet"'}</code>
          <span>{["From previous snapshot", "Copied from disk", "Written to snapshot"][props.step]}</span>
        </div>
      </div>
      <div class="walk-receipt"><span>Checkpoint</span><strong classList={{ "walk-ok": props.step === 2 }}>
        {props.step === 2 ? 'Saved · tone = "violet"' : "Awaiting capture"}
      </strong></div>
    </section>
  );
}
