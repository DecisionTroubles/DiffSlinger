import type { Component } from "solid-js";
import { createEffect, createMemo, createSignal, For, onCleanup, Show } from "solid-js";
import {
  zoomToModule,
  zoomToSymbol,
} from "../../features/explore/architectureStore";
import type { BlueprintModule } from "../../features/explore/exploreTypes";

interface DependencyGraphViewProps {
  modules: BlueprintModule[];
  activeSink: string | null;
}

interface WireSegment {
  key: string;
  from: string;
  to: string;
  path: string;
  count: number;
  boundary: boolean;
  midX: number;
  midY: number;
}

export const DependencyGraphView: Component<DependencyGraphViewProps> = (props) => {
  let containerRef: HTMLDivElement | undefined;
  const nodeRefs = new Map<string, HTMLElement>();
  const [hovered, setHovered] = createSignal<string | null>(null);
  const [wires, setWires] = createSignal<WireSegment[]>([]);
  const [canvasSize, setCanvasSize] = createSignal({ w: 1200, h: 600 });

  const tiers = createMemo(() => {
    const byTier = new Map<number, BlueprintModule[]>();
    for (const m of props.modules) {
      const list = byTier.get(m.tier) ?? [];
      list.push(m);
      byTier.set(m.tier, list);
    }
    return [...byTier.entries()]
      .sort((a, b) => a[0] - b[0])
      .map(([tier, items]) => ({ tier, items }));
  });

  const hoveredLinks = createMemo(() => {
    const h = hovered();
    if (!h) return null;
    const mod = props.modules.find((m) => m.path === h);
    if (!mod) return null;
    return {
      incoming: new Set(mod.incoming.map((l) => l.path)),
      outgoing: new Set(mod.outgoing.map((l) => l.path)),
    };
  });

  function recomputeWires() {
    if (!containerRef) return;
    const rootRect = containerRef.getBoundingClientRect();
    setCanvasSize({
      w: Math.max(containerRef.scrollWidth, Math.ceil(rootRect.width)),
      h: Math.max(containerRef.scrollHeight, Math.ceil(rootRect.height)),
    });
    const rects = new Map<string, { x: number; y: number; w: number; h: number }>();
    for (const [path, el] of nodeRefs.entries()) {
      const r = el.getBoundingClientRect();
      rects.set(path, {
        x: r.left - rootRect.left + containerRef.scrollLeft,
        y: r.top - rootRect.top + containerRef.scrollTop,
        w: r.width,
        h: r.height,
      });
    }

    const next: WireSegment[] = [];
    for (const mod of props.modules) {
      const fromRect = rects.get(mod.path);
      if (!fromRect) continue;
      for (const link of mod.outgoing) {
        const toRect = rects.get(link.path);
        if (!toRect) continue;
        const goingDown = toRect.y > fromRect.y + fromRect.h * 0.5;
        const goingUp = fromRect.y > toRect.y + toRect.h * 0.5;
        let x1: number;
        let y1: number;
        let x2: number;
        let y2: number;
        let d: string;
        if (goingDown) {
          x1 = fromRect.x + fromRect.w / 2;
          y1 = fromRect.y + fromRect.h;
          x2 = toRect.x + toRect.w / 2;
          y2 = toRect.y;
          const dy = Math.max(28, (y2 - y1) * 0.5);
          d = `M ${x1} ${y1} C ${x1} ${y1 + dy}, ${x2} ${y2 - dy}, ${x2} ${y2}`;
        } else if (goingUp) {
          x1 = fromRect.x + fromRect.w / 2;
          y1 = fromRect.y;
          x2 = toRect.x + toRect.w / 2;
          y2 = toRect.y + toRect.h;
          const dy = Math.max(28, (y1 - y2) * 0.5);
          d = `M ${x1} ${y1} C ${x1} ${y1 - dy}, ${x2} ${y2 + dy}, ${x2} ${y2}`;
        } else {
          // Same tier: connect cleanly along top arc
          const leftToRight = toRect.x > fromRect.x;
          x1 = leftToRight ? fromRect.x + fromRect.w : fromRect.x;
          y1 = fromRect.y + fromRect.h / 2;
          x2 = leftToRight ? toRect.x : toRect.x + toRect.w;
          y2 = toRect.y + toRect.h / 2;
          const lift = Math.min(34, Math.abs(x2 - x1) * 0.25);
          d = `M ${x1} ${y1} Q ${(x1 + x2) / 2} ${Math.min(y1, y2) - lift}, ${x2} ${y2}`;
        }
        next.push({
          key: `${mod.path}->${link.path}`,
          from: mod.path,
          to: link.path,
          path: d,
          count: link.edgeCount,
          boundary: link.boundaryCount > 0,
          midX: (x1 + x2) / 2,
          midY: (y1 + y2) / 2,
        });
      }
    }
    setWires(next);
  }

  createEffect(() => {
    void props.modules;
    const raf = window.requestAnimationFrame(() => recomputeWires());
    const observer = new ResizeObserver(() => recomputeWires());
    if (containerRef) observer.observe(containerRef);
    onCleanup(() => {
      window.cancelAnimationFrame(raf);
      observer.disconnect();
    });
  });

  function nodeState(mod: BlueprintModule): "self" | "in" | "out" | "dim" | "normal" {
    if (props.activeSink) {
      return mod.sinks.includes(props.activeSink) ? "out" : "dim";
    }
    const h = hovered();
    const links = hoveredLinks();
    if (!h || !links) return "normal";
    if (mod.path === h) return "self";
    if (links.incoming.has(mod.path)) return "in";
    if (links.outgoing.has(mod.path)) return "out";
    return "dim";
  }

  function wireState(wire: WireSegment): "in" | "out" | "dim" | "normal" {
    const h = hovered();
    if (!h) return "normal";
    if (wire.to === h) return "in";
    if (wire.from === h) return "out";
    return "dim";
  }

  return (
    <div class="dag-stage" ref={containerRef}>
      <svg
        class="dag-wires"
        width={canvasSize().w}
        height={canvasSize().h}
        aria-hidden="true"
      >
        <For each={wires()}>
          {(wire) => {
            const st = () => wireState(wire);
            return (
              <g class={`dag-wire state-${st()}`} classList={{ ipc: wire.boundary }}>
                <path d={wire.path} />
                <Show when={st() === "in" || st() === "out"}>
                  <g transform={`translate(${wire.midX}, ${wire.midY})`}>
                    <rect x="-18" y="-9" width="36" height="18" rx="3" />
                    <text text-anchor="middle" dominant-baseline="central">
                      {wire.boundary ? "IPC" : wire.count}
                    </text>
                  </g>
                </Show>
              </g>
            );
          }}
        </For>
      </svg>

      <div class="dag-tiers">
        <For each={tiers()}>
          {(row, idx) => (
            <div class="dag-tier">
              <div class="dag-tier-tag">
                {idx() === 0
                  ? "Entries / Consumers"
                  : idx() === tiers().length - 1 && tiers().length > 1
                    ? "Foundations / Shared"
                    : `Layer ${idx() + 1}`}
              </div>
              <div class="dag-tier-nodes">
                <For each={row.items}>
                  {(mod) => {
                    const st = () => nodeState(mod);
                    return (
                      <article
                        ref={(el) => nodeRefs.set(mod.path, el)}
                        class={`dag-node rel-${st()}`}
                        classList={{ crate: mod.kind === "crate", boundary: mod.commandCount > 0 }}
                        onPointerEnter={() => setHovered(mod.path)}
                        onPointerLeave={() => setHovered(null)}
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
                          </span>
                        </div>

                        <Show when={mod.description}>
                          <p class="dag-desc">{mod.description}</p>
                        </Show>

                        <Show when={mod.sinks.length > 0}>
                          <div class="bp-mod-sinks">{mod.sinks.join(" · ")}</div>
                        </Show>

                        <Show when={mod.keyTypes.length > 0 || mod.keySymbols.length > 0}>
                          <div class="bp-mod-syms">
                            <For each={mod.keyTypes.slice(0, 2)}>
                              {(ty) => (
                                <button
                                  type="button"
                                  class="bp-sym type"
                                  onClick={(e) => {
                                    e.stopPropagation();
                                    void zoomToSymbol(ty.symbolId, { modulePath: mod.path });
                                  }}
                                >
                                  {ty.name}
                                </button>
                              )}
                            </For>
                            <For each={mod.keySymbols.slice(0, 4)}>
                              {(sym) => (
                                <button
                                  type="button"
                                  class="bp-sym"
                                  classList={{ cmd: sym.kind === "command" }}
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

                        <div class="bp-mod-edges">
                          <span class="bp-edge-in">
                            {mod.incoming.length > 0 ? `← ${mod.incoming.length} callers` : "top-level"}
                          </span>
                          <span class="bp-edge-out">
                            {mod.outgoing.length > 0 ? `→ ${mod.outgoing.length} deps` : "leaf"}
                          </span>
                        </div>
                      </article>
                    );
                  }}
                </For>
              </div>
            </div>
          )}
        </For>
      </div>
    </div>
  );
};
