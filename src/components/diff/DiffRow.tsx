import type { Component, JSX } from "solid-js";
import { For, Show } from "solid-js";
import type { DiffMode, DiffRow as DiffRowModel } from "../../domain/review";
import type { Pocket } from "../../domain/pocket";
import type { SyntaxToken } from "../../domain/syntax";

interface DiffRowProps {
  row: DiffRowModel;
  mode: DiffMode;
  pockets: Pocket[];
  oldTokens?: SyntaxToken[];
  newTokens?: SyntaxToken[];
  selected: boolean;
  onPocketClick: (id: string) => void;
}

export const DiffRow: Component<DiffRowProps> = (props) => (
  <div
    class={`diff-row ${props.row.kind} ${props.mode}`}
    classList={{ selected: props.selected }}
    data-row-id={props.row.id}
    data-old-line={props.row.oldLine ?? undefined}
    data-new-line={props.row.newLine ?? undefined}
  >
    <Show when={props.mode === "unified"} fallback={<SplitRow row={props.row} oldTokens={props.oldTokens} newTokens={props.newTokens} />}>
      <div class="line-number old">{props.row.oldLine ?? ""}</div>
      <div class="line-number new">{props.row.newLine ?? ""}</div>
      <div class="change-sign">{signFor(props.row.kind)}</div>
      <SyntaxCode content={props.row.content} tokens={props.row.kind === "deletion" ? props.oldTokens : props.newTokens} />
    </Show>
    <Show when={props.pockets.length > 0}>
      <div class="row-pockets">
        <For each={props.pockets}>
          {(pocket) => (
            <button type="button" class={`pocket-marker ${pocket.status}`} onClick={() => props.onPocketClick(pocket.id)}>
              {pocket.title}<span>{pocket.messages.length}</span>
            </button>
          )}
        </For>
      </div>
    </Show>
  </div>
);

const SplitRow: Component<{ row: DiffRowModel; oldTokens?: SyntaxToken[]; newTokens?: SyntaxToken[] }> = (props) => (
  <>
    <div class="split-side old-side">
      <div class="line-number">{props.row.oldLine ?? ""}</div>
      <div class="change-sign">{props.row.kind === "deletion" ? "−" : " "}</div>
      <SyntaxCode content={props.row.kind === "addition" ? "" : props.row.content} tokens={props.row.kind === "addition" ? undefined : props.oldTokens} />
    </div>
    <div class="split-side new-side">
      <div class="line-number">{props.row.newLine ?? ""}</div>
      <div class="change-sign">{props.row.kind === "addition" ? "+" : " "}</div>
      <SyntaxCode content={props.row.kind === "deletion" ? "" : props.row.content} tokens={props.row.kind === "deletion" ? undefined : props.newTokens} />
    </div>
  </>
);

const SyntaxCode: Component<{ content: string; tokens?: SyntaxToken[] }> = (props) => (
  <code class="code-text">
    <Show when={props.tokens?.length} fallback={props.content || " "}>
      <For each={props.tokens}>{(token) => <span style={tokenStyle(token)}>{token.content}</span>}</For>
    </Show>
  </code>
);

function tokenStyle(token: SyntaxToken): JSX.CSSProperties {
  const style = token.fontStyle ?? 0;
  return {
    color: token.color,
    "font-style": style & 1 ? "italic" : "normal",
    "font-weight": style & 2 ? "700" : "400",
    "text-decoration": style & 4 ? "underline" : "none",
  };
}

function signFor(kind: DiffRowModel["kind"]): string {
  if (kind === "addition") return "+";
  if (kind === "deletion") return "−";
  return " ";
}
