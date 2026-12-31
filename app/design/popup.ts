/** The extension's popup with a made-up answer; `?light` for its theme. */
import "../src/styles/tokens.css";
import "../../browser-extension/popup.css";
import script from "../../browser-extension/popup.js?url";
import page from "../../browser-extension/popup.html?raw";

const options = new URLSearchParams(location.search);
if (options.has("light")) document.documentElement.dataset.theme = "light";

// Proposed in P.2 for popup.css, which the shipped extension still has as is.
const proposed = document.createElement("style");
proposed.textContent = `.site-tile { color: var(--on-color, var(--text-strong)); }
  .paused .badge { color: var(--warning, var(--state-afk)); }`;
document.head.append(proposed);

const body = new DOMParser().parseFromString(page, "text/html").body;
document.body.append(...body.childNodes);

const status = {
  tracking: true,
  site: { domain: "example.com", today_ms: 2_520_000 },
  today_used_ms: 21_660_000,
};
Object.assign(window, {
  chrome: {
    runtime: {
      getManifest: () => ({ version: "0.7.0" }),
      connect: () => undefined,
      onMessage: { addListener: () => undefined },
      sendMessage: () =>
        Promise.resolve({ connected: true, appSeenMs: Date.now(), status }),
    },
    tabs: { query: () => Promise.resolve([{ url: "https://example.com/" }]) },
  },
});
await import(/* @vite-ignore */ script);
