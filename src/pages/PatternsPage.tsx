import type { Component } from "solid-js";
import { createEffect, createMemo, createSignal, For, onCleanup, Show } from "solid-js";
import { useNavigate } from "@solidjs/router";
import { MarkdownContent } from "../components/pockets/MarkdownContent";
import * as api from "../features/explore/exploreApi";
import {
  architectureStore,
  openSymbolAsFlow,
  openSymbolsGroupAsFlow,
} from "../features/explore/architectureStore";
import type { PatternCard, PatternDetail } from "../features/explore/exploreTypes";
import { settingsStore } from "../features/settings/settingsStore";
import { explainWithCodex } from "../services/explanation";

export const PatternsPage: Component = () => {
  const navigate = useNavigate();
  const [query, setQuery] = createSignal("");
  const [kindFilter, setKindFilter] = createSignal("All");
  const [scope, setScope] = createSignal<"project" | "all">("project");
  const [cards, setCards] = createSignal<PatternCard[]>([]);
  const [loading, setLoading] = createSignal(false);
  const [error, setError] = createSignal<string | null>(null);
  const [selectedId, setSelectedId] = createSignal<string | null>(null);
  const [detail, setDetail] = createSignal<PatternDetail | null>(null);
  const [editing, setEditing] = createSignal(false);
  const [draftTitle, setDraftTitle] = createSignal("");
  const [draftProblem, setDraftProblem] = createSignal("");
  const [draftMechanism, setDraftMechanism] = createSignal("");
  const [draftConsequence, setDraftConsequence] = createSignal("");
  const [draftTradeoff, setDraftTradeoff] = createSignal("");
  const [aiPreview, setAiPreview] = createSignal(false);
  const [aiBusy, setAiBusy] = createSignal(false);
  const [aiResponse, setAiResponse] = createSignal<string | null>(null);

  const projectId = () => (scope() === "project" ? (architectureStore.project()?.id ?? null) : null);

  async function refreshList() {
    if (!api.isDesktopRuntime()) return;
    setLoading(true);
    setError(null);
    try {
      const list = await api.listPatterns(projectId(), query(), false);
      setCards(list);
      if (selectedId() && !list.some((item) => item.occurrenceId === selectedId())) {
        setSelectedId(null);
        setDetail(null);
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  }

  createEffect(() => {
    void projectId();
    void query();
    const timer = window.setTimeout(() => void refreshList(), 120);
    onCleanup(() => window.clearTimeout(timer));
  });

  const kinds = createMemo(() => {
    const set = new Set<string>(["All"]);
    for (const card of cards()) set.add(card.kind);
    return [...set];
  });

  const visibleCards = createMemo(() => {
    const filter = kindFilter();
    return filter === "All" ? cards() : cards().filter((c) => c.kind === filter);
  });

  async function selectPattern(occurrenceId: string) {
    setSelectedId(occurrenceId);
    setEditing(false);
    setAiPreview(false);
    setAiResponse(null);
    try {
      const loaded = await api.getPatternDetail(occurrenceId);
      setDetail(loaded);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }

  function startEditing(current: PatternDetail) {
    setDraftTitle(current.card.title);
    setDraftProblem(current.problem);
    setDraftMechanism(current.mechanism);
    setDraftConsequence(current.consequence);
    setDraftTradeoff(current.tradeoff ?? "");
    setEditing(true);
  }

  async function saveEdit(event: SubmitEvent) {
    event.preventDefault();
    const current = detail();
    if (!current) return;
    try {
      const updated = await api.updatePatternOccurrence({
        occurrenceId: current.card.occurrenceId,
        title: draftTitle(),
        problem: draftProblem(),
        mechanism: draftMechanism(),
        consequence: draftConsequence(),
        tradeoff: draftTradeoff().trim() || null,
      });
      setDetail(updated);
      setEditing(false);
      await refreshList();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }

  async function dismissSelected() {
    const current = detail();
    if (!current) return;
    await api.setPatternDismissed(current.card.occurrenceId, true);
    setSelectedId(null);
    setDetail(null);
    await refreshList();
  }

  const isCurrentProject = (current: PatternDetail) =>
    architectureStore.project()?.id === current.card.projectId;

  async function openAllParticipants(current: PatternDetail) {
    if (!isCurrentProject(current)) return;
    const ids = current.participants
      .map((p) => p.symbolId)
      .filter((id): id is number => id !== null);
    if (ids.length === 0) return;
    navigate("/");
    await openSymbolsGroupAsFlow(current.card.title, ids);
  }

  async function openSingleParticipant(current: PatternDetail, symbolId: number) {
    if (!isCurrentProject(current)) return;
    navigate("/");
    await openSymbolAsFlow(symbolId);
  }

  const aiPromptFor = (current: PatternDetail) => {
    const lines = [
      `Explain this codebase pattern clearly and concisely in plain English for an engineer trying to understand the architecture.`,
      `Pattern: ${current.card.title} (${current.card.technicalName})`,
      `Summary: ${current.problem} ${current.mechanism} ${current.consequence}`,
      `Participants:`,
      ...current.participants.slice(0, 8).map(
        (p) => `- [${p.role}] ${p.relPath}:${p.startLine} (${p.symbolName}): ${p.excerpt}`,
      ),
      `Cover: why this pattern exists here, how the pieces coordinate, and one realistic pitfall to watch for.`,
    ];
    return lines.join("\n");
  };

  async function runAiExplain(current: PatternDetail) {
    const root = architectureStore.project()?.rootPath;
    if (!root) return;
    const settings = settingsStore.settings();
    setAiBusy(true);
    setError(null);
    try {
      const text = await explainWithCodex({
        repositoryPath: root,
        prompt: aiPromptFor(current),
        command: settings.codexCommand,
        model: settings.codexModel,
      });
      setAiResponse(text);
      setAiPreview(false);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setAiBusy(false);
    }
  }

  return (
    <main class="patterns-page">
      <header class="patterns-header">
        <div>
          <h1>Codebase Patterns</h1>
          <p>Detected architectural and concurrency patterns linked directly to live code pieces.</p>
        </div>
        <div class="patterns-controls">
          <input
            type="search"
            class="patterns-search"
            value={query()}
            onInput={(e) => setQuery(e.currentTarget.value)}
            placeholder="Search patterns or intent…"
          />
          <div class="segmented" role="group" aria-label="Pattern scope">
            <button
              type="button"
              classList={{ active: scope() === "project" }}
              onClick={() => setScope("project")}
            >
              Current project
            </button>
            <button
              type="button"
              classList={{ active: scope() === "all" }}
              onClick={() => setScope("all")}
            >
              All projects
            </button>
          </div>
        </div>
      </header>

      <div class="patterns-filters" role="tablist" aria-label="Filter by kind">
        <For each={kinds()}>
          {(kind) => (
            <button
              type="button"
              role="tab"
              class="filter-pill"
              classList={{ active: kindFilter() === kind }}
              onClick={() => setKindFilter(kind)}
            >
              {kind}
            </button>
          )}
        </For>
        <Show when={error()}>{(msg) => <span class="patterns-error" role="alert">{msg()}</span>}</Show>
      </div>

      <Show
        when={api.isDesktopRuntime()}
        fallback={<p class="patterns-empty">Open Patterns in the desktop app to inspect the local SQLite catalog.</p>}
      >
        <div class="patterns-body" classList={{ "has-detail": detail() !== null }}>
          <section class="patterns-list" aria-busy={loading()}>
            <Show
              when={visibleCards().length > 0}
              fallback={
                <div class="patterns-empty">
                  <strong>{loading() ? "Scanning patterns…" : "No patterns found yet"}</strong>
                  <p>Open a project in Explore to index its AST and automatically surface structural patterns.</p>
                </div>
              }
            >
              <For each={visibleCards()}>
                {(card) => (
                  <button
                    type="button"
                    class="pattern-card"
                    classList={{ active: selectedId() === card.occurrenceId, stale: card.status === "stale" }}
                    onClick={() => void selectPattern(card.occurrenceId)}
                  >
                    <div class="pattern-card-top">
                      <span class="pattern-kind">{card.kind} · {card.scale}</span>
                      <span class="pattern-meta">
                        <Show when={scope() === "all"}><span>{card.projectName} · </span></Show>
                        {card.participantCount} {card.participantCount === 1 ? "piece" : "pieces"}
                      </span>
                    </div>
                    <strong class="pattern-title">{card.title}</strong>
                    <span class="pattern-tech">{card.technicalName}</span>
                    <p class="pattern-consequence">{card.consequence}</p>
                  </button>
                )}
              </For>
            </Show>
          </section>

          <Show when={detail()}>
            {(current) => (
              <article class="pattern-detail">
                <header class="pattern-detail-head">
                  <div>
                    <span class="pattern-kind">
                      {current().card.kind} · {current().card.scale}
                      <Show when={current().card.userEdited}> · edited</Show>
                      <Show when={current().card.status === "stale"}> · stale</Show>
                    </span>
                    <h2>{current().card.title}</h2>
                    <div class="pattern-tech">{current().card.technicalName}</div>
                  </div>
                  <div class="pattern-detail-actions">
                    <button
                      type="button"
                      class="arch-primary-btn"
                      disabled={!isCurrentProject(current())}
                      title={isCurrentProject(current()) ? "Inspect these pieces in Architecture breakdown" : "Open this project first"}
                      onClick={() => void openAllParticipants(current())}
                    >
                      Open breakdown
                    </button>
                    <button
                      type="button"
                      class="arch-btn"
                      onClick={() => (editing() ? setEditing(false) : startEditing(current()))}
                    >
                      {editing() ? "Cancel" : "Edit"}
                    </button>
                    <button type="button" class="arch-btn" onClick={() => void dismissSelected()}>
                      Dismiss
                    </button>
                  </div>
                </header>

                <Show
                  when={!editing()}
                  fallback={
                    <form class="pattern-edit-form" onSubmit={(e) => void saveEdit(e)}>
                      <label>
                        Title
                        <input value={draftTitle()} onInput={(e) => setDraftTitle(e.currentTarget.value)} required />
                      </label>
                      <label>
                        Problem
                        <textarea rows={2} value={draftProblem()} onInput={(e) => setDraftProblem(e.currentTarget.value)} />
                      </label>
                      <label>
                        Mechanism
                        <textarea rows={2} value={draftMechanism()} onInput={(e) => setDraftMechanism(e.currentTarget.value)} />
                      </label>
                      <label>
                        Consequence
                        <textarea rows={2} value={draftConsequence()} onInput={(e) => setDraftConsequence(e.currentTarget.value)} />
                      </label>
                      <label>
                        Tradeoff
                        <textarea rows={2} value={draftTradeoff()} onInput={(e) => setDraftTradeoff(e.currentTarget.value)} />
                      </label>
                      <div class="pattern-edit-actions">
                        <button type="submit" class="arch-primary-btn">Save notes</button>
                      </div>
                    </form>
                  }
                >
                  <dl class="pattern-claims">
                    <dt>Problem</dt><dd>{current().problem}</dd>
                    <dt>Mechanism</dt><dd>{current().mechanism}</dd>
                    <dt>Consequence</dt><dd>{current().consequence}</dd>
                    <Show when={current().tradeoff}>
                      {(t) => <><dt>Tradeoff</dt><dd>{t()}</dd></>}
                    </Show>
                  </dl>
                </Show>

                <section class="pattern-participants">
                  <h3>Connected code pieces</h3>
                  <For each={current().participants}>
                    {(part) => (
                      <div class="participant-row">
                        <div class="participant-head">
                          <span class="participant-role">{part.role}</span>
                          <code>{part.relPath}:{part.startLine}</code>
                          <Show when={part.symbolId !== null && isCurrentProject(current())}>
                            <button
                              type="button"
                              class="arch-btn"
                              onClick={() => part.symbolId !== null && void openSingleParticipant(current(), part.symbolId)}
                            >
                              Inspect
                            </button>
                          </Show>
                        </div>
                        <pre class="participant-excerpt"><code>{part.excerpt}</code></pre>
                      </div>
                    )}
                  </For>
                </section>

                <section class="pattern-ai-box">
                  <div class="pattern-ai-head">
                    <span>Deep explanation (optional)</span>
                    <button
                      type="button"
                      class="arch-btn"
                      disabled={aiBusy() || !architectureStore.project()}
                      onClick={() => setAiPreview((v) => !v)}
                    >
                      {aiBusy() ? "Asking Codex…" : "Explain with Codex"}
                    </button>
                  </div>
                  <Show when={aiPreview()}>
                    <div class="pattern-ai-preview">
                      <p>
                        Will send {current().participants.length} bounded excerpts (~{aiPromptFor(current()).length} bytes)
                        from <code>{architectureStore.project()?.name}</code> to <code>{settingsStore.settings().codexCommand}</code> in read-only mode.
                      </p>
                      <div class="pattern-edit-actions">
                        <button type="button" class="arch-primary-btn" disabled={aiBusy()} onClick={() => void runAiExplain(current())}>
                          Send to Codex
                        </button>
                        <button type="button" class="arch-btn" onClick={() => setAiPreview(false)}>Cancel</button>
                      </div>
                    </div>
                  </Show>
                  <Show when={aiResponse()}>
                    {(md) => (
                      <div class="pattern-ai-output">
                        <MarkdownContent content={md()} />
                      </div>
                    )}
                  </Show>
                </section>
              </article>
            )}
          </Show>
        </div>
      </Show>
    </main>
  );
};

export default PatternsPage;
