import React from "react";
import ReactDOM from "react-dom/client";
import "@fontsource-variable/inter";
import "@fontsource-variable/space-grotesk";
import "../src/styles/tokens.css";
import "../src/overlay/overlay.css";
import "../src/widget/widget.css";
import { Overlay } from "../src/overlay/Overlay";
import { Widget } from "../src/widget/Widget";
import { installFake } from "./fake/install";
import { Marker } from "./marker/Marker";

const widget = new URLSearchParams(location.search).has("widget");
installFake(
  widget ? "widget" : "overlay",
  new URLSearchParams(location.search),
);

// The tray window's size (`src-tauri/src/widget.rs`).
if (widget) {
  document.body.style.width = "320px";
  document.body.style.height = "220px";
  document.body.style.outline = "1px solid var(--border)";
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    {widget ? <Widget /> : <Overlay />}
    <Marker />
  </React.StrictMode>,
);
