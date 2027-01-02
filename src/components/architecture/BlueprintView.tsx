import type { Component } from "solid-js";
import { createMemo, createSignal, For, Match, Show, Switch } from "solid-js";
import {
  architectureStore,
  zoomToModule,
  zoomToSymbol,
} from "../../features/explore/architectureStore";
import type { BlueprintDisplayMode, BlueprintModule } from "../../features/explore/exploreTypes";
import { DependencyGraphView } from "./DependencyGraphView";
import { StructureTreeView } from "./StructureTreeView";

const LAYER_ORDER = [
  "UI Views",
  "State & Logic",
  "API & Entry",
  "IPC & API",
  "Backend & Storage",
  "Domain & Utils",
];

export const BlueprintView: Component = () => {
  const [hoveredMod, setHoveredMod] = createSignal<string | null>(null);
  const [activeSink, setActiveSink] = createSignal<string | null>(null);

  const bp = () => architectureStore.blueprint();

  const groupedLayers = createMemo(() => {
    const mods = bp()?.modules ?? [];
    const byLayer = new Map<string, BlueprintModule[]>();
    for (const m of mods) {
      const list = byLayer.get(m.layer) ?? [];
      list.push(m);
      byLayer.set(m.layer, list);
    }
    const ordered: { layer: string; modules: BlueprintModule[] }[] = [];
    for (const layer of LAYER_ORDER) {
      const list = byLayer.get(layer);
      if (list && list.length > 0) ordered.push({ layer, modules: list });
    }
    for (const [layer, list] of byLayer.entries()) {
      if (!LAYER_ORDER.includes(layer) && list.length > 0) {
        ordered.push({ layer, modules: list });
      }
    }
    return ordered;
  });

  const hoveredLinks = createMemo(() => {
    const h = hoveredMod();
    if (!h) return null;
    const target = bp()?.modules.find((m) => m.path === h);
    if (!target) return null;
    return {
      incoming: new Set(target.incoming.map((l) => l.path)),
      outgoing: new Set(target.outgoing.map((l) => l.path)),
    };
  });

  function relationState(mod: BlueprintModule): "self" | "in" | "out" | "dim" | "normal" {
    const sink = activeSink();
    if (sink) {
      return mod.sinks.includes(sink) ? "out" : "dim";
    }
    const h = hoveredMod();
    const links = hoveredLinks();
    if (!h || !links) return "normal";
    if (mod.path === h) return "self";
    if (links.incoming.has(mod.path)) return "in";
    if (links.outgoing.has(mod.path)) return "out";
    return "dim";
  }

  return (
    <div class="bp-view">
      <div class="bp-inner">
        <header class="bp-head">
          <div class="bp-head-left">
            <div class="bp-mode-switch" role="tablist" aria-label="Blueprint layout">
              {(["graph", "layers", "tree"] as BlueprintDisplayMode[]).map((m) => (
                <button
                  type="button"
                  role="tab"
                  classList={{ active: architectureStore.blueprintMode() === m }}
                  onClick={() => architectureStore.setBlueprintMode(m)}
                >
                  {m === "graph" ? "Graph" : m === "layers" ? "Layers" : "Tree"}
                </button>
              ))}
            </div>

            <div class="bp-head-meta">
              <Show when={(bp()?.languages.length ?? 0) > 0}>
                <span class="bp-langs">{bp()?.languages.join(" · ")}</span>
                <span>·</span>
              </Show>
              <Show when={bp()?.isWorkspace}>
                <span class="crate-badge">workspace</span>
                <span>·</span>
              </Show>
              <span>
                {bp()?.modules.length ?? 0} {bp()?.isWorkspace ? "crates" : "modules"}
              </span>
              <span>·</span>
              <span>{bp()?.fileCount ?? 0} files</span>
              <span>·</span>
              <span>{bp()?.symbolCount ?? 0} symbols</span>
              <Show when={(bp()?.understoodSymbols ?? 0) > 0}>
                <span>·</span>
                <span class="bp-read-stat">
                  {bp()?.understoodSymbols}/{bp()?.totalReadableSymbols} read
                </span>
              </Show>
            </div>
          </div>

          <Show when={(bp()?.sinks.length ?? 0) > 0}>
            <div class="bp-sink-filters" aria-label="Highlight modules by sink">
              <span class="bp-filter-label">Sink:</span>
              <For each={bp()?.sinks}>
                {(sink) => (
                  <button
                    type="button"
                    class="bp-sink-pill"
                    classList={{ active: activeSink() === sink.name }}
                    onClick={() =>
                      setActiveSink((cur) => (cur === sink.name ? null : sink.name))
                    }
                  >
                    {sink.name} <small>{sink.symbolCount}</small>
                  </button>
                )}
              </For>
            </div>
          </Show>
        </header>

        <Switch>
          <Match when={architectureStore.blueprintMode() === "graph"}>
            <DependencyGraphView
              modules={bp()?.modules ?? []}
              activeSink={activeSink()}
            />
          </Match>

          <Match when={architectureStore.blueprintMode() === "tree"}>
            <StructureTreeView
              modules={bp()?.modules ?? []}
              activeSink={activeSink()}
            />
          </Match>

          <Match when={architectureStore.blueprintMode() === "layers"}>
            <div class="bp-layers">
              <For each={groupedLayers()}>
                {(group) => (
                  <section class="bp-layer">
                    <div class="bp-layer-label">
                      <span>{group.layer}</span>
                      <small>{group.modules.length}</small>
                    </div>

                    <div class="bp-mod-grid">
                      <For each={group.modules}>
                        {(mod) => {
                          const state = () => relationState(mod);
                          return (
                            <article
                              class={`bp-mod rel-${state()}`}
                              classList={{ boundary: mod.commandCount > 0 }}
                              onPointerEnter={() => setHoveredMod(mod.path)}
                              onPointerLeave={() => setHoveredMod(null)}
                              onClick={() => void zoomToModule(mod.path)}
                            >
                              <div class="bp-mod-top">
                                <span class="dag-node-title">
                                  <Show when={mod.kind === "crate"}>
                                    <span class="crate-badge">crate</span>
                                  </Show>
                                  <strong class="bp-mod-name" title={mod.path}>
                                    {mod.label}
                                  </strong>
                                </span>
                                <span class="bp-mod-counts">
                                  {mod.fileCount}f · {mod.symbolCount}s
                                  <Show when={mod.noteCount > 0}>
                                    <span class="note-pill-mini"> · {mod.noteCount}n</span>
                                  </Show>
                                  <Show when={mod.understoodCount > 0}>
                                    <span class="bp-check"> · {mod.understoodCount}✓</span>
                                  </Show>
                                </span>
                              </div>

                              <Show when={mod.description}>
                                <p class="dag-desc">{mod.description}</p>
                              </Show>

                              <Show when={mod.sinks.length > 0}>
                                <div class="bp-mod-sinks">{mod.sinks.join(" · ")}</div>
                              </Show>

                              <Show when={mod.keySymbols.length > 0 || mod.keyTypes.length > 0}>
                                <div class="bp-mod-syms">
                                  <For each={mod.keyTypes.slice(0, 2)}>
                                    {(ty) => (
                                      <button
                                        type="button"
                                        class="bp-sym type"
                                        title={`Type ${ty.name} (${ty.relPath}:${ty.startLine})`}
                                        onClick={(e) => {
                                          e.stopPropagation();
                                          void zoomToSymbol(ty.symbolId, { modulePath: mod.path });
                                        }}
                                      >
                                        {ty.name}
                                      </button>
                                    )}
                                  </For>
                                  <For each={mod.keySymbols.slice(0, 5)}>
                                    {(sym) => (
                                      <button
                                        type="button"
                                        class="bp-sym"
                                        classList={{ cmd: sym.kind === "command" }}
                                        title={`${sym.kind} ${sym.name} (${sym.relPath}:${sym.startLine})`}
                                        onClick={(e) => {
                                          e.stopPropagation();
                                          void zoomToSymbol(sym.symbolId, { modulePath: mod.path });
                                        }}
                                      >
                                        {sym.name}
                                      </button>
                                    )}
                                  </For>
                                </div>
                              </Show>

                              <Show when={mod.incoming.length > 0 || mod.outgoing.length > 0}>
                                <div class="bp-mod-edges">
                                  <Show when={mod.incoming.length > 0}>
                                    <span class="bp-edge-in" title="Called by">
                                      ← {mod.incoming.slice(0, 2).map((l) => l.label).join(", ")}
                                      {mod.incoming.length > 2 ? ` +${mod.incoming.length - 2}` : ""}
                                    </span>
                                  </Show>
                                  <Show when={mod.outgoing.length > 0}>
                                    <span class="bp-edge-out" title="Calls into">
                                      → {mod.outgoing.slice(0, 2).map((l) => l.label).join(", ")}
                                      {mod.outgoing.length > 2 ? ` +${mod.outgoing.length - 2}` : ""}
                                    </span>
                                  </Show>
                                </div>
                              </Show>
                            </article>
                          );
                        }}
                      </For>
                    </div>
                  </section>
                )}
              </For>
            </div>
          </Match>
        </Switch>

        <Show when={(bp()?.coreTypes.length ?? 0) > 0}>
          <section class="bp-types-strip">
            <span class="bp-types-label">Core data shapes</span>
            <div class="bp-types-list">
              <For each={(bp()?.coreTypes ?? []).slice(0, 10)}>
                {(ty) => (
                  <button
                    type="button"
                    class="bp-type-chip"
                    title={`${ty.kind} ${ty.qualifiedName} · ${ty.relPath}:${ty.startLine}`}
                    onClick={() => void zoomToSymbol(ty.symbolId)}
                  >
                    <small>{ty.kind}</small>
                    <strong>{ty.name}</strong>
                  </button>
                )}
              </For>
            </div>
          </section>
        </Show>
      </div>
    </div>
  );
};
