import type { Component, JSX } from "solid-js";
import { Icon, type IconName } from "./Icon";

export const IconButton: Component<{
  icon: IconName;
  label: string;
  active?: boolean;
  disabled?: boolean;
  onClick?: JSX.EventHandlerUnion<HTMLButtonElement, MouseEvent>;
}> = (props) => (
  <button
    class="icon-button"
    classList={{ active: props.active }}
    type="button"
    title={props.label}
    aria-label={props.label}
    aria-pressed={props.active}
    disabled={props.disabled}
    onClick={props.onClick}
  >
    <Icon name={props.icon} />
  </button>
);

