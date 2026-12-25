// @ts-check
// The connection to the app through the native host: connect, keep it
// alive, answer the app, reconnect with backoff (SPEC §7.3).

import { HOST_NAME } from "./flavour.js";
import {
  BACKOFF_MIN_MS,
  KEEPALIVE_MS,
  detectBrowser,
  helloMessage,
  keepaliveMessage,
  nextBackoff,
} from "./protocol.js";
import { FOCUS_CHECK_MS } from "./report.js";
import {
  sendActiveTab,
  sendAudible,
  sendVideo,
  setVideoOff,
} from "./reports.js";
import { forgetPort, messageType, send, session } from "./session.js";
import { OFF_RETRY_MS, isVideoOff } from "./switch.js";

/** @type {ReturnType<typeof setInterval> | undefined} */
let keepaliveTimer;
/** @type {ReturnType<typeof setTimeout> | undefined} */
let reconnectTimer;
/** @type {ReturnType<typeof setInterval> | undefined} */
let focusTimer;

const browserName = detectBrowser(
  /** @type {{userAgentData?: {brands: {brand: string}[]}}} */ (navigator)
    .userAgentData?.brands,
  "brave" in navigator,
);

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

/** The app (re)connected: tell it everything again. */
function resync() {
  sendHello();
  void sendActiveTab();
  session.lastAudible = null;
  void sendAudible();
  session.lastVideo = null;
  sendVideo();
}

/** The app's status: for the popup, and the Video module's switch. */
function onStatus(/** @type {unknown} */ msg) {
  session.switchedOff = false;
  session.lastStatus = msg;
  void setVideoOff(isVideoOff(msg));
  void chrome.runtime.sendMessage({ t: "status", status: msg }).catch(() => {
    // No popup open.
  });
}

/** @param {unknown} msg */
function onAppMessage(msg) {
  session.lastAppMessageMs = Date.now();
  session.backoff = BACKOFF_MIN_MS;
  switch (messageType(msg)) {
    case "resync":
      resync();
      break;
    case "bye":
      // The Browser module is off: let go of the host, so it ends too.
      session.switchedOff = true;
      session.port?.disconnect();
      onPortGone();
      break;
    case "hello_ack":
    case "status":
      onStatus(msg);
      break;
    case "aliases":
    case "quick_add_result":
      // For the popup, if it is still open.
      void chrome.runtime.sendMessage(msg).catch(() => {});
      break;
    default:
      break;
  }
}

function onPortGone() {
  // Reading lastError marks it handled (host missing, not registered).
  void chrome.runtime.lastError;
  clearInterval(keepaliveTimer);
  clearInterval(focusTimer);
  forgetPort();
  scheduleReconnect();
}

function scheduleReconnect() {
  if (reconnectTimer !== undefined) return;
  reconnectTimer = setTimeout(
    connect,
    session.switchedOff ? OFF_RETRY_MS : session.backoff,
  );
  session.backoff = nextBackoff(session.backoff);
}

export function connect() {
  reconnectTimer = undefined;
  session.lastAppMessageMs = 0;
  session.lastStatus = null;
  try {
    session.port = chrome.runtime.connectNative(HOST_NAME);
  } catch {
    scheduleReconnect();
    return;
  }
  session.port.onMessage.addListener(onAppMessage);
  session.port.onDisconnect.addListener(onPortGone);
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
