// @ts-check
// The toolbar popup (task 4.7): asks the background for the app's status
// every second and renders `popupView`. It sends nothing anywhere else.
import {
  POPUP_POLL_MS,
  POPUP_PORT,
  hostOf,
  isLight,
  popupView,
  siteColor,
} from "./popupModel.js";
import { viewOrOff } from "./switch.js";

const openedMs = Date.now();
const version = chrome.runtime.getManifest().version;

/** @type {import("./popupModel.js").PopupReply | null} */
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

/**
 * A message box without a label: badge, title, text and the foot.
 * @param {[string, string, string, string]} texts
 */
function fill([badge, title, text, foot]) {
  el("badge-text").textContent = badge;
  el("box-label").textContent = "";
  el("box-title").textContent = title;
  el("box-text").textContent = text;
  el("foot-left").textContent = foot;
}

/**
 * The views without a site: paused, not running, switched off.
 * @param {{state: "paused", title: string} | {state: "private"}
 *   | {state: "down"} | {state: "off"}} v
 */
function renderIdle(v) {
  switch (v.state) {
    case "private":
      fill([
        "Private mode",
        "Private mode is on",
        "Everything is recorded as Private time only. Turn it off in the app or its tray icon.",
        "Updates within 2 s",
      ]);
      break;
    case "paused":
      fill([
        "Paused",
        v.title,
        "Nothing is recorded. Resume from the app or its tray icon.",
        "Updates within 2 s",
      ]);
      break;
    case "down":
      fill([
        "Not connected",
        "Tracker not running",
        "Start Activity Tracker to record sites. The extension sends nothing anywhere else.",
        "Reconnects on its own",
      ]);
      break;
    case "off":
      fill([
        "Switched off",
        "Browser module is off",
        "Switch it on in Activity Tracker, Settings, Modules. Nothing is sent meanwhile.",
        "Reconnects when it is on",
      ]);
      break;
  }
}

/**
 * The site the app named in this view, if it did.
 * @param {ReturnType<typeof popupView> | {state: "off"}} v
 */
function domainOf(v) {
  return v.state === "tracking" ? (v.site?.domain ?? null) : null;
}

const THEME = "theme";

/** The theme of the app, kept so that the popup opens in it. */
function renderTheme() {
  const said = last?.status?.theme;
  if (said) localStorage.setItem(THEME, said);
  const system = matchMedia("(prefers-color-scheme: light)").matches;
  const light = isLight(localStorage.getItem(THEME), system);
  document.documentElement.dataset.theme = light ? "light" : "dark";
}

function render() {
  renderTheme();
  const v = viewOrOff(last, () => popupView(last, Date.now(), openedMs));
  renderTile(domainOf(v));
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
    default:
      renderIdle(v);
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
    setHost(hostOf(url));
    /** @type {import("./popupModel.js").PopupReply | undefined} */
    const reply = await chrome.runtime.sendMessage({ t: "get_status", url });
    last = reply ?? null;
  } catch {
    last = null;
  }
  render();
}

/** The host of the popup's tab; none: nothing to hide. */
let host = /** @type {string | null} */ (null);
const hide = /** @type {HTMLButtonElement} */ (el("hide"));

function setHost(/** @type {string | null} */ next) {
  host = next;
  hide.disabled = next === null;
}

// The app's window does the rest: it asks for the PIN where one is needed.
hide.addEventListener("click", () => {
  void chrome.runtime.sendMessage({ t: "open_rule", host }).then(() => {
    window.close();
  });
});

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
      status: /** @type {import("./popupModel.js").AppStatus} */ (msg.status),
    };
    render();
  }
  return false;
});

render();
void poll();
setInterval(() => void poll(), POPUP_POLL_MS);
