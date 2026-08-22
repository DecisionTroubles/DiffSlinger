import type { Component } from "solid-js";

interface IconProps {
  class?: string;
}

export const FolderIcon: Component<IconProps> = (props) => (
  <svg class={`entry-icon ${props.class ?? ""}`} viewBox="0 0 16 16" width="13" height="13" aria-hidden="true">
    <path
      d="M1.5 3.5A1.5 1.5 0 0 1 3 2h3.2c.4 0 .8.16 1.06.44L8.5 3.7H13a1.5 1.5 0 0 1 1.5 1.5v7.3a1.5 1.5 0 0 1-1.5 1.5H3a1.5 1.5 0 0 1-1.5-1.5V3.5Z"
      fill="none"
      stroke="currentColor"
      stroke-width="1.2"
      stroke-linejoin="round"
    />
  </svg>
);

export const FileIcon: Component<IconProps> = (props) => (
  <svg class={`entry-icon ${props.class ?? ""}`} viewBox="0 0 16 16" width="12" height="12" aria-hidden="true">
    <path
      d="M4 1.75h5L12.25 5v9.25H4V1.75Z"
      fill="none"
      stroke="currentColor"
      stroke-width="1.2"
      stroke-linejoin="round"
    />
    <path d="M9 2v3.25h3.25" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" />
  </svg>
);
