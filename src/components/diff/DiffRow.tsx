import type { Component, JSX } from "solid-js";
import { For, Show } from "solid-js";
import type { DiffRow as DiffRowModel } from "../../domain/review";
import type { Pocket } from "../../domain/pocket";
import type { SyntaxToken } from "../../domain/syntax";
import type { TextRange } from "../../lib/intralineDiff";

interface DiffRowProps {
  row: DiffRowModel;
  side?: "old" | "new";
  pockets: Pocket[];
  oldTokens?: SyntaxToken[];
  newTokens?: SyntaxToken[];
  selected: boolean;
  changedRanges: TextRange[];
  onPocketClick: (id: string) => void;
}

export const DiffRow: Component<DiffRowProps> = (props) => (
  <div
    class={`diff-row ${props.row.kind} ${props.side ? "split-side " + props.side + "-side" : "unified"}`}
    classList={{ selected: props.selected }}
    data-row-id={props.row.id}
    data-old-line={props.row.oldLine ?? undefined}
    data-new-line={props.row.newLine ?? undefined}
  >
    <Show when={props.side !== "new"}><div class="line-number old">{props.row.oldLine ?? ""}</div></Show>
    <Show when={props.side !== "old"}><div class="line-number new">{props.row.newLine ?? ""}</div></Show>
    <div class="change-sign">{signFor(props.row.kind)}</div>
    <SyntaxCode content={props.row.content} tokens={props.side === "old" || props.row.kind === "deletion" ? props.oldTokens : props.newTokens} changedRanges={props.changedRanges} />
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

const SyntaxCode: Component<{ content: string; tokens?: SyntaxToken[]; changedRanges: TextRange[] }> = (props) => (
  <code class="code-text">
    <For each={contentParts(props.content || " ", props.tokens, props.changedRanges)}>
      {(part) => <span classList={{ "inline-change": part.changed }} style={part.token ? tokenStyle(part.token) : undefined}>{part.content}</span>}
    </For>
  </code>
);

interface ContentPart {
  content: string;
  changed: boolean;
  token?: SyntaxToken;
}

function contentParts(content: string, tokens: SyntaxToken[] | undefined, ranges: TextRange[]): ContentPart[] {
  const matchingTokens = tokens?.length && tokens.map((token) => token.content).join("") === content ? tokens : undefined;
  const tokenParts = matchingTokens ?? [{ content }];
  const parts: ContentPart[] = [];
  let offset = 0;
  for (const token of tokenParts) {
    let cursor = 0;
    while (cursor < token.content.length) {
      const absolute = offset + cursor;
      const active = ranges.find((range) => absolute >= range.start && absolute < range.end);
      const nextBoundary = active?.end ?? Math.min(...ranges.filter((range) => range.start > absolute).map((range) => range.start), offset + token.content.length);
      const end = Math.min(token.content.length, cursor + Math.max(1, nextBoundary - absolute));
      parts.push({ content: token.content.slice(cursor, end), changed: Boolean(active), token: matchingTokens ? token : undefined });
      cursor = end;
    }
    offset += token.content.length;
  }
  return parts;
}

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
