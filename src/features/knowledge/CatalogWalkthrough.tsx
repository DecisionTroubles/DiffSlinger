import { createSignal, For, onMount, Show } from "solid-js";
import { FileRaceScene } from "../../components/walkthroughs/FileRaceScene";
import type { EvidenceLink, Frame } from "./catalog";
import { EvidenceInspector } from "./EvidenceInspector";
import "../../styles/walkthroughs.css";

export function CatalogWalkthrough(props: {
  title: string;
  frames: Frame[];
  references: EvidenceLink[];
  onClose: () => void;
}) {
  let dialog!: HTMLDialogElement;
  const [position, setPosition] = createSignal(0);
  const [source, setSource] = createSignal<string>();
  const frame = () => props.frames[position()];
  const last = () => position() === props.frames.length - 1;

  function go(next: number) {
    if (next < 0 || next >= props.frames.length) return;
    setSource(undefined);
    setPosition(next);
  }

  onMount(() => dialog.showModal());

  return (
    <dialog ref={dialog} class="walk-dialog" aria-labelledby="catalog-walkthrough-title" onClose={props.onClose}
      onKeyDown={(event) => {
        if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
        if (event.target instanceof Element && event.target.closest("pre")) return;
        if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
        event.preventDefault();
        go(position() + (event.key === "ArrowRight" ? 1 : -1));
      }}>
      <header class="walk-top">
        <button type="button" autofocus onClick={() => dialog.close()}>Back to catalog</button>
        <strong id="catalog-walkthrough-title">{props.title}</strong>
      </header>
      <div class="walk-content">
        <div class="walk-story" aria-live="polite">
          <div class="walk-caption">Illustrative scenario · Frame {position() + 1} of {props.frames.length}</div>
          <h1>{frame().title}</h1>
          <p>{frame().explanation}</p>
        </div>
        <div class="walk-panels">
          <FileRaceScene step={frame().sceneStep} guarded awaitingDecision={!!frame().question} onSelectLayout={() => go(1)} />
          <aside class="walk-source">
            <Show when={frame().question} fallback={
              <Show when={frame().evidenceId} keyed>
                {(evidenceId) => (
                  <>
                    <button class="knowledge-button" type="button" aria-expanded={source() === evidenceId}
                      onClick={() => setSource(source() === evidenceId ? undefined : evidenceId)}>
                      {source() === evidenceId ? "Hide supporting code" : "Show supporting code"}
                    </button>
                    <Show when={last()}>
                      <div class="knowledge-references">
                        <For each={props.references.filter((link) => link.id !== evidenceId)}>
                          {(link) => (
                            <button class="knowledge-button" type="button" title={link.role} aria-expanded={source() === link.id}
                              onClick={() => setSource(source() === link.id ? undefined : link.id)}>
                              <code>{link.symbol}</code>
                            </button>
                          )}
                        </For>
                      </div>
                    </Show>
                    <Show when={source()} keyed>{(id) => <EvidenceInspector id={id} />}</Show>
                  </>
                )}
              </Show>
            }>
              {(question) => <p class="knowledge-question">{question()}</p>}
            </Show>
          </aside>
        </div>
        <footer class="walk-controls">
          <button type="button" disabled={!position()} onClick={() => go(position() - 1)}>Previous frame</button>
          <button type="button" class="walk-primary" onClick={() => last() ? dialog.close() : go(position() + 1)}>
            {last() ? "Finish" : frame().question ? "Reveal what happens" : "Next frame"}
          </button>
        </footer>
      </div>
    </dialog>
  );
}
