import type { Component } from "solid-js";

const MIN_WIDTH = 230;
const MAX_WIDTH = 520;
const DEFAULT_WIDTH = 320;

export const SidebarResizeHandle: Component<{
  width: number;
  onWidthChange: (width: number) => void;
}> = (props) => {
  let startX = 0;
  let startWidth = 0;
  let dragging = false;

  const resize = (width: number) => props.onWidthChange(Math.min(MAX_WIDTH, Math.max(MIN_WIDTH, width)));

  return (
    <div
      class="sidebar-resizer"
      role="separator"
      aria-label="Resize changes sidebar"
      aria-orientation="vertical"
      aria-valuemin={MIN_WIDTH}
      aria-valuemax={MAX_WIDTH}
      aria-valuenow={props.width}
      tabIndex={0}
      onDblClick={() => resize(DEFAULT_WIDTH)}
      onKeyDown={(event) => {
        if (event.key === "ArrowLeft") resize(props.width - 16);
        else if (event.key === "ArrowRight") resize(props.width + 16);
        else return;
        event.preventDefault();
      }}
      onPointerDown={(event) => {
        dragging = true;
        startX = event.clientX;
        startWidth = props.width;
        event.currentTarget.setPointerCapture(event.pointerId);
        event.currentTarget.classList.add("dragging");
      }}
      onPointerMove={(event) => {
        if (dragging) resize(startWidth + event.clientX - startX);
      }}
      onPointerUp={(event) => {
        dragging = false;
        event.currentTarget.releasePointerCapture(event.pointerId);
        event.currentTarget.classList.remove("dragging");
      }}
    />
  );
};
