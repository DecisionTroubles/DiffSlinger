import type { Component } from "solid-js";

export type IconName = "sidebar" | "pockets" | "settings" | "nvim" | "chevron-left" | "chevron-right" | "chevron-down" | "plus" | "check" | "close" | "search";

const paths: Record<IconName, string> = {
  sidebar: "M4 5h16v14H4zM9 5v14",
  pockets: "M5 5h14v10H9l-4 4zm4 4h6m-6 3h4",
  settings: "M12 9a3 3 0 100 6 3 3 0 000-6zm0-6v2m0 14v2M3 12h2m14 0h2M5.6 5.6L7 7m10 10 1.4 1.4M18.4 5.6L17 7M7 17l-1.4 1.4",
  nvim: "M6 5v12l5 3V8l7-3v12",
  "chevron-left": "M15 5l-7 7 7 7",
  "chevron-right": "M9 5l7 7-7 7",
  "chevron-down": "M5 9l7 7 7-7",
  plus: "M12 5v14M5 12h14",
  check: "M5 12l4 4L19 6",
  close: "M6 6l12 12M18 6L6 18",
  search: "M11 5a6 6 0 100 12 6 6 0 000-12zm4.5 10.5L20 20",
};

export const Icon: Component<{ name: IconName; size?: number }> = (props) => (
  <svg
    aria-hidden="true"
    class="icon"
    width={props.size ?? 18}
    height={props.size ?? 18}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.7"
    stroke-linecap="round"
    stroke-linejoin="round"
  >
    <path d={paths[props.name]} />
  </svg>
);
