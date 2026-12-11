// @ts-check
// The toolbar popup (task 4.7): asks the background for the app's status
// every second and renders `popupView`. It sends nothing anywhere else.
import { POPUP_POLL_MS, POPUP_PORT, popupView, siteColor } from "./lib.js";

const openedMs = Date.now();
const version = chrome.runtime.getManifest().version;

/** @type {import("./lib.js").PopupReply | null} */
let last = null;

/**
 * @param {string} id
 * @returns {HTMLElement}
 */
function el(id) {
  const e = document.getElementById(id);
  if (!e) throw new Error(`popup: #${id} missing`);
  return e;
}

/**
 * The site's badge (task 4.6.2): its initial on its color; hidden without
 * a site.
 * @param {string | null} domain
 */
function renderTile(domain) {
  const tile = el("box-tile");
  tile.hidden = domain === null;
  if (domain === null) return;
  tile.textContent = domain.charAt(0).toUpperCase();
  tile.style.background = `var(--site-${String(siteColor(domain))})`;
}

function render() {
  const v = popupView(last, Date.now(), openedMs);
  renderTile(v.state === "tracking" ? (v.site?.domain ?? null) : null);
  const root = document.querySelector(".popup");
  if (root) root.className = `popup ${v.state}`;
  el("version").textContent = `v${version}`;
  switch (v.state) {
    case "tracking":
      el("badge-text").textContent = "Tracking";
      el("box-label").textContent = "This site";
      el("box-title").textContent = v.site?.domain ?? "No site";
      el("box-text").textContent = v.site
        ? `${v.site.today} today`
        : "Browser pages, private tabs and aliases show no site.";
      el("foot-left").textContent =
        v.usedToday === null ? "" : `Today ${v.usedToday} used`;
      break;
    case "paused":
      el("badge-text").textContent = "Paused";
      el("box-label").textContent = "";
      el("box-title").textContent = v.title;
      el("box-text").textContent =
        "Nothing is recorded. Resume from the app or its tray icon.";
      el("foot-left").textContent = "Updates within 2 s";
      break;
    case "down":
      el("badge-text").textContent = "Not connected";
      el("box-label").textContent = "";
      el("box-title").textContent = "Tracker not running";
      el("box-text").textContent =
        "Start Activity Tracker to record sites. The extension sends nothing anywhere else.";
      el("foot-left").textContent = "Reconnects on its own";
      break;
  }
}

// Kept open while the popup is shown: the background then treats the
// browser window as still focused (task 4.7.1).
chrome.runtime.connect({ name: POPUP_PORT });

/**
 * The URL of the active tab of this popup's own window (task 4.7.1); none
 * in an incognito window (task 4.12).
 */
async function ownTabUrl() {
  try {
    const [tab] = await chrome.tabs.query({
      active: true,
      currentWindow: true,
    });
    return tab?.incognito ? undefined : tab?.url;
  } catch {
    return undefined;
  }
}

async function poll() {
  try {
    const url = await ownTabUrl();
    /** @type {import("./lib.js").PopupReply | undefined} */
    const reply = await chrome.runtime.sendMessage({ t: "get_status", url });
    last = reply ?? null;
  } catch {
    last = null;
  }
  render();
}

// A status pushed by the app (pause changed) shows at once.
chrome.runtime.onMessage.addListener((/** @type {unknown} */ msg) => {
  if (
    typeof msg === "object" &&
    msg !== null &&
    "t" in msg &&
    msg.t === "status" &&
    "status" in msg &&
    last
  ) {
    last = {
      ...last,
      appSeenMs: Date.now(),
      status: /** @type {import("./lib.js").AppStatus} */ (msg.status),
    };
    render();
  }
  return false;
});

render();
void poll();
setInterval(() => void poll(), POPUP_POLL_MS);
