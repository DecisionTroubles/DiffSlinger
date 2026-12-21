import { createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { Icon } from "../common/Icon";
import { CheckpointScene } from "./CheckpointScene";
import { FileRaceScene } from "./FileRaceScene";
import { SourceEvidence } from "./SourceEvidence";
import { checkpoint, race, type Lesson } from "./lessons";
import "../../styles/walkthroughs.css";

export default function WalkthroughWorkspace(props: { onClose: () => void }) {
  let dialog!: HTMLDialogElement;
  let timer: number | undefined;
  const [lesson, setLesson] = createSignal(race);
  const [step, setStep] = createSignal(0);
  const [guarded, setGuarded] = createSignal(true);
  const [playing, setPlaying] = createSignal(false);
  const frame = () => lesson().frames[step()];
  const last = () => step() === lesson().frames.length - 1;
  const mismatch = () => lesson() === race && !guarded() && last();

  function stopReplay() {
    window.clearTimeout(timer);
    setPlaying(false);
  }

  function go(index: number) {
    stopReplay();
    setStep(Math.max(0, Math.min(index, lesson().frames.length - 1)));
  }

  function choose(next: Lesson) {
    go(0);
    setGuarded(true);
    setLesson(next);
  }

  function replayRace() {
    go(0);
    setGuarded(!guarded());
    setPlaying(true);
    timer = window.setTimeout(() => {
      setStep(1);
      timer = window.setTimeout(() => {
        setStep(2);
        setPlaying(false);
      }, 1100);
    }, 850);
  }

  function advance() {
    if (!last()) go(step() + 1);
    else if (lesson() === race) replayRace();
    else go(0);
  }

  onMount(() => dialog.showModal());
  onCleanup(() => window.clearTimeout(timer));

  return (
    <dialog ref={dialog} class="walk-dialog" aria-labelledby="walk-name" onClose={props.onClose}
      onKeyDown={(event) => {
        if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
        if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
          if (event.target instanceof Element && event.target.closest(".walk-code")) return;
          event.preventDefault();
          go(step() + (event.key === "ArrowRight" ? 1 : -1));
        }
      }}>
      <div class="walk-shell">
        <header class="walk-top">
          <button type="button" class="walk-back" autofocus onClick={() => dialog.close()}><Icon name="chevron-left" size={15} /> Back to diff</button>
          <strong id="walk-name">Diffslinger walkthroughs</strong>
        </header>
        <div class="walk-content">
          <nav class="walk-topics" aria-label="Choose a walkthrough">
            <For each={[race, checkpoint]}>{(item) => <button type="button" aria-pressed={lesson() === item}
              onClick={() => choose(item)}>{item.name}</button>}</For>
          </nav>
          <div class="walk-story" aria-live="polite" aria-atomic="true">
            <div class="walk-caption">Frame {step() + 1} / {lesson().frames.length}
              <Show when={lesson() === race && !guarded()}> · Guard disabled</Show>
            </div>
            <h1>{mismatch() ? "The wrong patch wins." : frame().title}</h1>
            <p>{mismatch() ? "The title still says layout.ts, but the diff now shows the color change from theme.ts. Removing one guard let an older request replace the newer patch." : frame().description}</p>
          </div>
          <div class="walk-panels">
            <Show when={lesson() === race} fallback={<CheckpointScene step={step()} />}>
              <FileRaceScene step={step()} guarded={guarded()} onSelectLayout={() => go(1)} />
            </Show>
            <SourceEvidence lesson={lesson()} frame={frame()} skipped={mismatch()} />
          </div>
          <footer class="walk-controls">
            <span class="walk-keys"><kbd>←</kbd> <kbd>→</kbd> Step through</span>
            <button type="button" disabled={step() === 0} onClick={() => go(step() - 1)}>Back</button>
            <button type="button" class="walk-primary" onClick={() => playing() ? stopReplay() : advance()}>
              {playing() ? "Pause replay" : mismatch() ? "Replay with the guard" : frame().action}<Icon name="chevron-right" size={15} />
            </button>
          </footer>
        </div>
      </div>
    </dialog>
  );
}
