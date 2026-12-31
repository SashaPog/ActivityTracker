import React from "react";
import ReactDOM from "react-dom/client";
import "@fontsource-variable/inter";
import "@fontsource-variable/space-grotesk";
import "../src/styles/tokens.css";
import App from "../src/App";
import { installFake } from "./fake/install";
import { Marker } from "./marker/Marker";
import { stopMotion, Switch } from "./Switch";

const options = new URLSearchParams(location.search);
if (options.has("still")) stopMotion();
installFake("main", options);

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
    <Marker />
    <Switch options={options} />
  </React.StrictMode>,
);
