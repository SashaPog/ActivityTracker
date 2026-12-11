// @ts-check
// Service worker (SPEC §7.3): keeps a Native Messaging port to the host and
// reports the active tab of the focused window. URLs and titles go only to
// the local host, never to the network.

import { HOST_NAME } from "./flavour.js";
import {
  BACKOFF_MIN_MS,
  KEEPALIVE_MS,
  audibleMessage,
  detectBrowser,
  POPUP_PORT,
  focusNoneMessage,
  getStatusMessage,
  helloMessage,
  isRelevantChange,
  keepaliveMessage,
  nextBackoff,
  onFocusAction,
  tabMessage,
} from "./lib.js";

/** @type {chrome.runtime.Port | null} */
let port = null;
let backoff = BACKOFF_MIN_MS;
/** @type {ReturnType<typeof setInterval> | undefined} */
let keepaliveTimer;
/** @type {ReturnType<typeof setTimeout> | undefined} */
let reconnectTimer;
/** The last `hello_ack` / `status` from the app, for the popup. */
/** @type {unknown} */
let lastStatus = null;
/** When the app last sent anything (ms); 0 = never on this port. */
let lastAppMessageMs = 0;
/** Open popups (ports named {@link POPUP_PORT}). */
let popups = 0;

const browserName = detectBrowser(
  /** @type {{userAgentData?: {brands: {brand: string}[]}}} */ (navigator)
    .userAgentData?.brands,
  "brave" in navigator,
);

/**
 * The `t` of a message, if it has one.
 * @param {unknown} msg
 * @returns {unknown}
 */
function messageType(msg) {
  return typeof msg === "object" && msg !== null && "t" in msg
    ? msg.t
    : undefined;
}

/** @param {object} msg */
function send(msg) {
  if (!port) return;
  try {
    port.postMessage(msg);
  } catch {
    // The port died; onDisconnect reconnects.
  }
}

function sendHello() {
  send(helloMessage(browserName, chrome.runtime.getManifest().version));
}

/**
 * Sends the active tab of the last focused window, or `focus_none`. While a
 * popup is open the window counts as focused: the popup belongs to it.
 */
async function sendActiveTab() {
  try {
    const win = await chrome.windows.getLastFocused();
    if (!win.focused && popups === 0) {
      send(focusNoneMessage(Date.now()));
      return;
    }
    const [tab] = await chrome.tabs.query({ active: true, windowId: win.id });
    const msg = tab ? tabMessage(tab, Date.now()) : null;
    if (msg) send(msg);
  } catch {
    // No windows (browser closing).
  }
}

async function sendAudible() {
  try {
    send(audibleMessage(await chrome.tabs.query({ audible: true })));
  } catch {
    // Ignore: sent again on the next change.
  }
}

/** @param {unknown} msg */
function onAppMessage(msg) {
  lastAppMessageMs = Date.now();
  backoff = BACKOFF_MIN_MS;
  switch (messageType(msg)) {
    case "resync":
      // The app (re)connected: tell it everything again.
      sendHello();
      void sendActiveTab();
      void sendAudible();
      break;
    case "hello_ack":
    case "status":
      lastStatus = msg;
      void chrome.runtime
        .sendMessage({ t: "status", status: msg })
        .catch(() => {
          // No popup open.
        });
      break;
    default:
      break;
  }
}

function connect() {
  reconnectTimer = undefined;
  lastAppMessageMs = 0;
  lastStatus = null;
  try {
    port = chrome.runtime.connectNative(HOST_NAME);
  } catch {
    scheduleReconnect();
    return;
  }
  port.onMessage.addListener(onAppMessage);
  port.onDisconnect.addListener(() => {
    // Reading lastError marks it handled (host missing, not registered).
    void chrome.runtime.lastError;
    port = null;
    clearInterval(keepaliveTimer);
    lastStatus = null;
    lastAppMessageMs = 0;
    scheduleReconnect();
  });
  // Dropped by the host until the app is there; the app's `resync` asks
  // again.
  sendHello();
  void sendActiveTab();
  clearInterval(keepaliveTimer);
  keepaliveTimer = setInterval(() => {
    send(keepaliveMessage(Date.now()));
  }, KEEPALIVE_MS);
}

function scheduleReconnect() {
  if (reconnectTimer !== undefined) return;
  reconnectTimer = setTimeout(connect, backoff);
  backoff = nextBackoff(backoff);
}

chrome.tabs.onActivated.addListener(() => {
  void sendActiveTab();
});

chrome.tabs.onUpdated.addListener((_tabId, change, tab) => {
  if (!isRelevantChange(change)) return;
  if (change.audible !== undefined) void sendAudible();
  if (tab.active) void sendActiveTab();
});

chrome.tabs.onRemoved.addListener(() => {
  void sendAudible();
});

chrome.windows.onFocusChanged.addListener((windowId) => {
  switch (onFocusAction(windowId, chrome.windows.WINDOW_ID_NONE, popups > 0)) {
    case "focus_none":
      // The browser lost focus, or an incognito/devtools window got it.
      send(focusNoneMessage(Date.now()));
      break;
    case "tab":
      void sendActiveTab();
      break;
    case "nothing":
      break;
  }
});

// The popup keeps a port open while it is shown (task 4.7.1). Opening it
// took the focus (a `focus_none` may already have gone out), so the tab is
// sent again; closing it re-checks the focus.
chrome.runtime.onConnect.addListener((p) => {
  if (p.name !== POPUP_PORT) return;
  popups += 1;
  void sendActiveTab();
  p.onDisconnect.addListener(() => {
    popups = Math.max(0, popups - 1);
    void sendActiveTab();
  });
});

// The popup asks for the status (task 4.7).
chrome.runtime.onMessage.addListener(
  (/** @type {unknown} */ msg, _sender, reply) => {
    if (messageType(msg) === "get_status") {
      const url =
        typeof msg === "object" && msg !== null && "url" in msg
          ? msg.url
          : undefined;
      send(getStatusMessage(typeof url === "string" ? url : undefined));
      reply({
        connected: port !== null,
        appSeenMs: lastAppMessageMs,
        status: lastStatus,
      });
    }
    return false;
  },
);

connect();
