import type { Component } from "solid-js";
import { createMemo, For, Show } from "solid-js";
import {
  zoomToModule,
  zoomToSymbol,
} from "../../features/explore/architectureStore";
import type { BlueprintModule } from "../../features/explore/exploreTypes";

interface StructureTreeViewProps {
  modules: BlueprintModule[];
  activeSink: string | null;
}

interface TreeGroup {
  root: string;
  items: BlueprintModule[];
  files: number;
  symbols: number;
}

export const StructureTreeView: Component<StructureTreeViewProps> = (props) => {
  const groups = createMemo<TreeGroup[]>(() => {
    const map = new Map<string, BlueprintModule[]>();
    for (const mod of props.modules) {
      const root = mod.path.includes("/") ? mod.path.split("/")[0] : mod.kind === "crate" ? "workspace crates" : "root";
      const list = map.get(root) ?? [];
      list.push(mod);
      map.set(root, list);
    }
    return [...map.entries()]
      .map(([root, items]) => ({
        root,
        items: [...items].sort((a, b) => a.path.localeCompare(b.path)),
        files: items.reduce((s, m) => s + m.fileCount, 0),
        symbols: items.reduce((s, m) => s + m.symbolCount, 0),
      }))
      .sort((a, b) => b.files - a.files);
  });

  return (
    <div class="tree-view">
      <For each={groups()}>
        {(group) => (
          <section class="tree-group">
            <header class="tree-group-head">
              <strong>{group.root}</strong>
              <span>
                {group.items.length} modules · {group.files} files · {group.symbols} symbols
              </span>
            </header>

            <ul class="tree-rows">
              <For each={group.items}>
                {(mod) => {
                  const dimmed = () =>
                    props.activeSink !== null && !mod.sinks.includes(props.activeSink);
                  return (
                    <li class="tree-row-item" classList={{ dimmed: dimmed() }}>
                      <div class="tree-row-main" onClick={() => void zoomToModule(mod.path)}>
                        <span class="tree-branch">├─</span>
                        <Show when={mod.kind === "crate"}>
                          <span class="crate-badge">crate</span>
                        </Show>
                        <strong class="tree-name">{mod.label}</strong>
                        <span class="tree-path">{mod.path}</span>
                        <Show when={mod.description}>
                          <span class="tree-desc">— {mod.description}</span>
                        </Show>
                        <span class="tree-metrics">
                          {mod.fileCount}f · {mod.symbolCount}s
                          <Show when={mod.incoming.length > 0}>
                            <span> · ←{mod.incoming.length}</span>
                          </Show>
                          <Show when={mod.outgoing.length > 0}>
                            <span> · →{mod.outgoing.length}</span>
                          </Show>
                          <Show when={mod.noteCount > 0}>
                            <span class="note-pill-mini"> · {mod.noteCount}n</span>
                          </Show>
                        </span>
                      </div>

                      <Show when={mod.keyTypes.length > 0 || mod.keySymbols.length > 0 || mod.outgoing.length > 0}>
                        <div class="tree-row-sub">
                          <Show when={mod.outgoing.length > 0}>
                            <span class="tree-deps">
                              depends on {mod.outgoing.slice(0, 4).map((l) => l.label).join(", ")}
                              {mod.outgoing.length > 4 ? ` +${mod.outgoing.length - 4}` : ""}
                            </span>
                          </Show>
                          <div class="bp-mod-syms">
                            <For each={mod.keyTypes.slice(0, 2)}>
                              {(ty) => (
                                <button
                                  type="button"
                                  class="bp-sym type"
                                  onClick={() =>
                                    void zoomToSymbol(ty.symbolId, { modulePath: mod.path })
                                  }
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
                                  onClick={() =>
                                    void zoomToSymbol(sym.symbolId, { modulePath: mod.path })
                                  }
                                >
                                  {sym.name}
                                </button>
                              )}
                            </For>
                          </div>
                        </div>
                      </Show>
                    </li>
                  );
                }}
              </For>
            </ul>
          </section>
        )}
      </For>
    </div>
  );
};
