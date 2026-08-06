import type { Component } from "solid-js";
import { createMemo } from "solid-js";
import DOMPurify from "dompurify";
import { marked } from "marked";

export const MarkdownContent: Component<{ content: string }> = (props) => {
  const html = createMemo(() => DOMPurify.sanitize(marked.parse(props.content, {
    async: false,
    breaks: true,
    gfm: true,
  }) as string));

  return <div class="markdown-content" innerHTML={html()} />;
};
