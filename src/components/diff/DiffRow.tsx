import type { Component, JSX } from "solid-js";
import { For, Show } from "solid-js";
import type { DiffMode, DiffRow as DiffRowModel } from "../../domain/review";
import type { Pocket } from "../../domain/pocket";
import type { SyntaxToken } from "../../domain/syntax";
import type { TextRange } from "../../lib/intralineDiff";

interface DiffRowProps {
  left: DiffRowModel | null;
  right: DiffRowModel | null;
  mode: DiffMode;
  pockets: Pocket[];
  oldTokens?: SyntaxToken[];
  newTokens?: SyntaxToken[];
  selected: boolean;
  leftChanged: TextRange[];
  rightChanged: TextRange[];
  onPocketClick: (id: string) => void;
}

export const DiffRow: Component<DiffRowProps> = (props) => (
  <div
    class={`diff-row ${props.mode} ${props.mode === "unified" ? (props.left?.kind ?? "") : ""}`}
    classList={{ selected: props.selected }}
    data-row-id={props.left?.id ?? props.right?.id ?? ""}
    data-old-line={props.left?.oldLine ?? props.right?.oldLine ?? undefined}
    data-new-line={props.left?.newLine ?? props.right?.newLine ?? undefined}
  >
    <Show
      when={props.mode === "unified"}
      fallback={
        <SplitRow
          left={props.left}
          right={props.right}
          oldTokens={props.oldTokens}
          newTokens={props.newTokens}
          leftChanged={props.leftChanged}
          rightChanged={props.rightChanged}
        />
      }
    >
      <Show when={props.left} fallback={<><div class="line-number old" /><div class="line-number new" /><div class="change-sign"> </div></>}>
        {(row) => (
          <>
            <div class="line-number old">{row().oldLine ?? ""}</div>
            <div class="line-number new">{row().newLine ?? ""}</div>
            <div class="change-sign">{signFor(row().kind)}</div>
            <SyntaxCode
              content={row().content}
              tokens={row().kind === "deletion" ? props.oldTokens : props.newTokens}
              changedRanges={props.leftChanged}
            />
          </>
        )}
      </Show>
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

const SplitRow: Component<{
  left: DiffRowModel | null;
  right: DiffRowModel | null;
  oldTokens?: SyntaxToken[];
  newTokens?: SyntaxToken[];
  leftChanged: TextRange[];
  rightChanged: TextRange[];
}> = (props) => {
  const isHunk = () => props.left?.kind === "hunk" || props.right?.kind === "hunk";
  return (
    <Show when={!isHunk()} fallback={
      <div class="split-side hunk" style={{ "grid-column": "1 / -1" }}>
        <div class="line-number" />
        <div class="change-sign" />
        <SyntaxCode
          content={props.left?.content ?? props.right?.content ?? ""}
          tokens={undefined}
          changedRanges={[]}
        />
      </div>
    }>
      <div class="split-side old-side" classList={{ [props.left ? sideClass(props.left) : "empty"]: true }}>
        <div class="line-number">{props.left?.oldLine ?? ""}</div>
        <div classList={{ "change-sign": true }}>{props.left?.kind === "deletion" ? "−" : " "}</div>
        <SyntaxCode
          content={props.left && props.left.kind !== "addition" ? props.left.content : ""}
          tokens={props.left && props.left.kind !== "addition" ? props.oldTokens : undefined}
          changedRanges={props.left && props.left.kind !== "addition" ? props.leftChanged : []}
        />
      </div>
      <div class="split-side new-side" classList={{ [props.right ? sideClass(props.right) : "empty"]: true }}>
        <div class="line-number">{props.right?.newLine ?? ""}</div>
        <div class="change-sign">{props.right ? (props.right.kind === "addition" ? "+" : " ") : " "}</div>
        <SyntaxCode
          content={props.right && props.right.kind !== "deletion" ? props.right.content : ""}
          tokens={props.right && props.right.kind !== "deletion" ? props.newTokens : undefined}
          changedRanges={props.right && props.right.kind !== "deletion" ? props.rightChanged : []}
        />
      </div>
    </Show>
  );
};

function sideClass(row: DiffRowModel): string {
  return row.kind;
}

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
  const tokenParts = tokens?.length ? tokens : [{ content }];
  const parts: ContentPart[] = [];
  let offset = 0;
  for (const token of tokenParts) {
    let cursor = 0;
    while (cursor < token.content.length) {
      const absolute = offset + cursor;
      const active = ranges.find((range) => absolute >= range.start && absolute < range.end);
      const nextBoundary = active?.end ?? Math.min(...ranges.filter((range) => range.start > absolute).map((range) => range.start), offset + token.content.length);
      const end = Math.min(token.content.length, cursor + Math.max(1, nextBoundary - absolute));
      parts.push({ content: token.content.slice(cursor, end), changed: Boolean(active), token: tokens?.length ? token : undefined });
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
