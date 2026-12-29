import React from "react";
import ReactDOM from "react-dom/client";
import "@fontsource-variable/inter";
import "@fontsource-variable/space-grotesk";
import "../src/styles/tokens.css";
import App from "../src/App";
import { installFake } from "./fake/install";
import { Marker } from "./marker/Marker";

installFake("main", new URLSearchParams(location.search).has("empty"));

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
    <Marker />
  </React.StrictMode>,
);
