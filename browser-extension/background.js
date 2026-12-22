// @ts-check
// Service worker (SPEC §7.3): keeps a Native Messaging port to the host and
// reports the active tab of the focused window. URLs and titles go only to
// the local host, never to the network.

import { FLAVOUR, HOST_NAME } from "./flavour.js";
import {
  BACKOFF_MIN_MS,
  DEV_BADGE,
  FOCUS_CHECK_MS,
  KEEPALIVE_MS,
  POPUP_PORT,
  VideoPages,
  WINDOW_TYPES,
  audibleMessage,
  changesAudible,
  detectBrowser,
  focusReport,
  getStatusMessage,
  helloMessage,
  isRelevantChange,
  keepaliveMessage,
  nextBackoff,
  onFocusAction,
  reportKey,
  videoMessage,
} from "./lib.js";
import { ensureVideoScript, injectVideoScript } from "./inject.js";
import { OFF_RETRY_MS, VIDEO_STOP, isVideoOff } from "./switch.js";

/** @type {chrome.runtime.Port | null} */
let port = null;
let backoff = BACKOFF_MIN_MS;
/** @type {ReturnType<typeof setInterval> | undefined} */
let keepaliveTimer;
/** @type {ReturnType<typeof setTimeout> | undefined} */
let reconnectTimer;
/** @type {ReturnType<typeof setInterval> | undefined} */
let focusTimer;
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

// The dev copy marks its toolbar icon, so it is not mistaken for the
// installed one (task 4.9.2).
if (/** @type {string} */ (FLAVOUR) === "dev") {
  void chrome.action.setBadgeText({ text: DEV_BADGE.text }).catch(() => {});
  void chrome.action
    .setBadgeBackgroundColor({ color: DEV_BADGE.color })
    .catch(() => {});
  void chrome.action.setBadgeTextColor({ color: "#ffffff" }).catch(() => {});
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
  const version = chrome.runtime.getManifest().version;
  // "Allow in Incognito" (task 4.12); toggling it reloads the extension.
  chrome.extension.isAllowedIncognitoAccess().then(
    (allowed) => {
      send(helloMessage(browserName, version, allowed));
    },
    () => {
      send(helloMessage(browserName, version));
    },
  );
}

/** The last focus report sent on this port ({@link reportKey}). */
/** @type {string | null} */
let lastReport = null;

/**
 * Sends the active tab of the last focused window, or `focus_none`. While a
 * popup is open the window counts as focused: the popup belongs to it.
 * With `onlyChanges` (the periodic check) nothing is sent when the report
 * is the same as the last one.
 * @param {boolean} [onlyChanges]
 */
async function sendActiveTab(onlyChanges = false) {
  try {
    const win = await chrome.windows.getLastFocused({
      windowTypes: [...WINDOW_TYPES],
    });
    const [tab] =
      win.type === "devtools"
        ? []
        : await chrome.tabs.query({ active: true, windowId: win.id });
    const msg = focusReport(win, tab ?? null, popups > 0, Date.now());
    const key = reportKey(msg);
    if (!msg || (onlyChanges && key === lastReport)) return;
    lastReport = key;
    send(msg);
  } catch {
    // No windows (browser closing).
  }
}

let videoPages = new VideoPages();

/** The tabs of the last `audible` sent on this port, as JSON. */
/** @type {string | null} */
let lastAudible = null;

/**
 * Sends the tabs that play, if they changed. Called on every event that may
 * change them and every {@link FOCUS_CHECK_MS}, so a missed event is made
 * up for without a tab switch (task 5.6.1).
 */
async function sendAudible() {
  try {
    const tabs = await chrome.tabs.query({ audible: true });
    const videoTabs = videoOff ? new Set() : videoPages.tabs(Date.now());
    for (const id of videoTabs) {
      if (tabs.some((t) => t.id === id)) continue;
      // Gone since: the tab's removal is an event of its own.
      const tab = await chrome.tabs.get(id).catch(() => null);
      if (tab) tabs.push(tab);
    }
    const msg = audibleMessage(tabs, videoTabs);
    const key = JSON.stringify(msg.tabs);
    if (!port || key === lastAudible) return;
    lastAudible = key;
    send(msg);
  } catch {
    // Checked again soon.
  }
}

/** The app switched the Video module off (R.15.5). */
let videoOff = false;
/** The app said it is switched off (the Browser module), until it is back. */
let switchedOff = false;

/**
 * Follows the Video module of the app: off, the pages stop watching and
 * nothing is reported; on again, they get a new copy of the script.
 * @param {boolean} off
 */
async function setVideoOff(off) {
  if (off === videoOff) return;
  videoOff = off;
  if (off) {
    for (const t of await chrome.tabs.query({})) {
      if (t.id !== undefined) {
        chrome.tabs.sendMessage(t.id, { t: VIDEO_STOP }).catch(() => {});
      }
    }
    videoPages = new VideoPages();
    sendVideo();
    void sendAudible();
  } else {
    void injectVideoScript();
  }
}

/** The last `video` sent on this port. */
/** @type {boolean | null} */
let lastVideo = null;

/** Tells the app when a video starts or stops playing (SPEC §4.2.1). */
function sendVideo() {
  const playing = !videoOff && videoPages.playing(Date.now());
  if (playing === lastVideo) return;
  lastVideo = playing;
  send(videoMessage(playing));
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
      lastAudible = null;
      void sendAudible();
      lastVideo = null;
      sendVideo();
      break;
    case "bye":
      // The Browser module is off: let go of the host, so it ends too.
      switchedOff = true;
      port?.disconnect();
      onPortGone();
      break;
    case "hello_ack":
    case "status":
      switchedOff = false;
      lastStatus = msg;
      void setVideoOff(isVideoOff(msg));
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

function onPortGone() {
  // Reading lastError marks it handled (host missing, not registered).
  void chrome.runtime.lastError;
  port = null;
  clearInterval(keepaliveTimer);
  clearInterval(focusTimer);
  lastReport = lastAudible = lastVideo = lastStatus = null;
  lastAppMessageMs = 0;
  scheduleReconnect();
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
  port.onDisconnect.addListener(onPortGone);
  // Dropped by the host until the app is there; the app's `resync` asks
  // again.
  sendHello();
  void sendActiveTab();
  clearInterval(keepaliveTimer);
  keepaliveTimer = setInterval(() => {
    send(keepaliveMessage(Date.now()));
  }, KEEPALIVE_MS);
  // Focus events can be missed (e.g. coming back from another app right
  // after a reconnect): a stale `focus_none` would count as private time,
  // so the focus is checked again every 2 s (task 4.6.2).
  clearInterval(focusTimer);
  focusTimer = setInterval(() => {
    void sendActiveTab(true);
    sendVideo(); // pages that went silent
    void sendAudible();
  }, FOCUS_CHECK_MS);
}

function scheduleReconnect() {
  if (reconnectTimer !== undefined) return;
  reconnectTimer = setTimeout(connect, switchedOff ? OFF_RETRY_MS : backoff);
  backoff = nextBackoff(backoff);
}

chrome.tabs.onActivated.addListener(({ tabId }) => {
  void sendActiveTab();
  void chrome.tabs.get(tabId).then(ensureVideoScript, () => {});
});

chrome.tabs.onUpdated.addListener((_tabId, change, tab) => {
  if (changesAudible(change, tab, videoPages.tabs(Date.now()))) {
    void sendAudible();
  }
  if (change.audible === true) void ensureVideoScript(tab);
  if (!isRelevantChange(change)) return;
  if (tab.active) void sendActiveTab();
});

chrome.tabs.onRemoved.addListener((tabId) => {
  videoPages.removeTab(tabId);
  sendVideo();
  void sendAudible();
});

chrome.windows.onFocusChanged.addListener(
  (windowId) => {
    switch (
      onFocusAction(windowId, chrome.windows.WINDOW_ID_NONE, popups > 0)
    ) {
      case "focus_none":
      case "tab":
        // The browser lost focus (another app or an incognito window), or
        // a window got it (DevTools too): report what is focused now.
        void sendActiveTab();
        break;
      case "nothing":
        break;
    }
  },
  { windowTypes: [...WINDOW_TYPES] },
);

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

// The popup asks for the status (task 4.7); pages report their videos
// (`video.js`, SPEC §4.2.1).
chrome.runtime.onMessage.addListener(
  (/** @type {unknown} */ msg, sender, reply) => {
    if (messageType(msg) === "video") {
      const playing =
        typeof msg === "object" &&
        msg !== null &&
        "playing" in msg &&
        msg.playing === true;
      if (sender.tab?.id !== undefined) {
        videoPages.report(
          sender.tab.id,
          sender.frameId ?? 0,
          playing,
          Date.now(),
        );
        sendVideo();
        void sendAudible();
      }
    }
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
        off: switchedOff,
      });
    }
    return false;
  },
);

connect();
void injectVideoScript();
