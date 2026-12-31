/** The extension's popup with a made-up answer; `?light` for its theme. */
import "../src/styles/tokens.css";
import "../../browser-extension/popup.css";
import script from "../../browser-extension/popup.js?url";
import page from "../../browser-extension/popup.html?raw";

const options = new URLSearchParams(location.search);

const body = new DOMParser().parseFromString(page, "text/html").body;
document.body.append(...body.childNodes);

const status = {
  tracking: true,
  theme: options.has("light") ? "light" : "dark",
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
