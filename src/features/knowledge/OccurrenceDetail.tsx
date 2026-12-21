import { createResource, createSignal, For, Match, Show, Switch } from "solid-js";
import { catalogError, getOccurrence, type IdeaSummary } from "./catalog";
import { CatalogWalkthrough } from "./CatalogWalkthrough";
import { EvidenceInspector } from "./EvidenceInspector";

export function OccurrenceDetail(props: { idea: IdeaSummary }) {
  const [occurrence] = createResource(() => props.idea.occurrenceId, getOccurrence);
  const [evidenceId, setEvidenceId] = createSignal<string>();
  const [walking, setWalking] = createSignal(false);
  return (
    <section class="knowledge-detail" aria-labelledby="knowledge-occurrence-title">
      <p class="knowledge-label">{props.idea.behavior}</p>
      <h2 id="knowledge-occurrence-title">{props.idea.title}</h2>
      <Switch>
        <Match when={occurrence.error}>
          <p role="alert">{catalogError(occurrence.error)}</p>
        </Match>
        <Match when={occurrence.loading}>
          <p role="status">Loading occurrence…</p>
        </Match>
        <Match when={occurrence.state === "ready" && occurrence()} keyed>
          {(entry) => (
            <>
              <dl class="knowledge-claims">
                <dt>Problem</dt><dd>{entry.problem}</dd>
                <dt>Mechanism</dt><dd>{entry.mechanism}</dd>
                <dt>Consequence</dt><dd>{entry.consequence}</dd>
              </dl>
              <Show when={entry.frames.length}>
                <button type="button" class="knowledge-button knowledge-primary" aria-haspopup="dialog"
                  onClick={() => setWalking(true)}>Start walkthrough</button>
              </Show>
              <h3>Supporting code</h3>
              <div class="knowledge-references">
                <For each={entry.evidence}>
                  {(link) => (
                    <button type="button" class="knowledge-button" aria-expanded={evidenceId() === link.id}
                      title={link.role} onClick={() => setEvidenceId(evidenceId() === link.id ? undefined : link.id)}>
                      <code>{link.symbol}</code>
                    </button>
                  )}
                </For>
              </div>
              <Show when={evidenceId()} keyed>{(id) => <EvidenceInspector id={id} />}</Show>
              <Show when={walking()}>
                <CatalogWalkthrough title={props.idea.title} frames={entry.frames} references={entry.evidence}
                  onClose={() => setWalking(false)} />
              </Show>
            </>
          )}
        </Match>
      </Switch>
    </section>
  );
}
