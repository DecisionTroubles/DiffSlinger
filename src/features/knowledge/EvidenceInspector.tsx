import { createResource, Match, Switch } from "solid-js";
import { catalogError, getEvidence } from "./catalog";

export function EvidenceInspector(props: { id: string }) {
  const [evidence] = createResource(() => props.id, getEvidence);
  return (
    <section class="knowledge-evidence" aria-label="Source evidence">
      <Switch>
        <Match when={evidence.error}>
          <p role="alert">{catalogError(evidence.error)}</p>
        </Match>
        <Match when={evidence.loading}>
          <p role="status">Loading source…</p>
        </Match>
        <Match when={evidence.state === "ready" && evidence()} keyed>
          {(source) => (
            <>
              <strong><code>{source.symbol}</code></strong>
              <p>{source.role}</p>
              <div class="knowledge-source-path"><code>{source.path}:{source.startLine}</code></div>
              <pre tabIndex={0} aria-label={`Saved source at line ${source.startLine}`}><code>{source.excerpt}</code></pre>
              <small>Saved excerpt from the bundled DiffSlinger snapshot</small>
            </>
          )}
        </Match>
      </Switch>
    </section>
  );
}
