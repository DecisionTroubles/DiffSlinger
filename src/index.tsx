import { render } from "solid-js/web";
import { App } from "./app/App";
import "./styles/index.css";

const root = document.getElementById("root");

if (!root) {
  throw new Error("DiffSlinger root element is missing");
}

render(() => <App />, root);

