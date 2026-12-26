// @ts-check
// Service worker (SPEC §7.3): keeps a Native Messaging port to the host and
// reports the active tab of the focused window. URLs and titles go only to
// the local host, never to the network.

import { connect } from "./connection.js";
import { FLAVOUR } from "./flavour.js";
import { ensureVideoScript, injectVideoScript } from "./inject.js";
import { getStatusMessage, popupRequest } from "./protocol.js";
import {
  WINDOW_TYPES,
  changesAudible,
  isRelevantChange,
  focusChangeCounts,
} from "./report.js";
import { sendActiveTab, sendAudible, sendVideo } from "./reports.js";
import { isObject, messageType, send, session } from "./session.js";
import { DEV_BADGE, POPUP_PORT } from "./popupModel.js";

// The dev copy marks its toolbar icon, so it is not mistaken for the
// installed one (task 4.9.2).
if (/** @type {string} */ (FLAVOUR) === "dev") {
  void chrome.action.setBadgeText({ text: DEV_BADGE.text }).catch(() => {});
  void chrome.action
    .setBadgeBackgroundColor({ color: DEV_BADGE.color })
    .catch(() => {});
  void chrome.action.setBadgeTextColor({ color: "#ffffff" }).catch(() => {});
}

chrome.tabs.onActivated.addListener(({ tabId }) => {
  void sendActiveTab();
  void chrome.tabs.get(tabId).then(ensureVideoScript, () => {});
});

chrome.tabs.onUpdated.addListener((_tabId, change, tab) => {
  if (changesAudible(change, tab, session.videoPages.tabs(Date.now()))) {
    void sendAudible();
  }
  if (change.audible === true) void ensureVideoScript(tab);
  if (!isRelevantChange(change)) return;
  if (tab.active) void sendActiveTab();
});

chrome.tabs.onRemoved.addListener((tabId) => {
  session.videoPages.removeTab(tabId);
  sendVideo();
  void sendAudible();
});

chrome.windows.onFocusChanged.addListener(
  (windowId) => {
    // The browser lost focus (another app or an incognito window), or a
    // window got it (DevTools too): report what is focused now.
    if (
      focusChangeCounts(
        windowId,
        chrome.windows.WINDOW_ID_NONE,
        session.popups > 0,
      )
    ) {
      void sendActiveTab();
    }
  },
  { windowTypes: [...WINDOW_TYPES] },
);

// The popup keeps a port open while it is shown (task 4.7.1). Opening it
// took the focus (a `focus_none` may already have gone out), so the tab is
// sent again; closing it re-checks the focus.
chrome.runtime.onConnect.addListener((p) => {
  if (p.name !== POPUP_PORT) return;
  session.popups += 1;
  void sendActiveTab();
  p.onDisconnect.addListener(() => {
    session.popups = Math.max(0, session.popups - 1);
    void sendActiveTab();
  });
});

/**
 * A page reports whether its video plays (`video.js`, SPEC §4.2.1).
 * @param {unknown} msg
 * @param {chrome.runtime.MessageSender} sender
 */
function onVideoReport(msg, sender) {
  const tabId = sender.tab?.id;
  if (tabId === undefined) return;
  const playing = isObject(msg) && "playing" in msg && msg.playing === true;
  session.videoPages.report(tabId, sender.frameId ?? 0, playing, Date.now());
  sendVideo();
  void sendAudible();
}

/**
 * @param {unknown} msg
 * @param {chrome.runtime.MessageSender} sender
 */
function onGenreReport(msg, sender) {
  // Nothing of an incognito window is kept.
  if (sender.tab === undefined || sender.tab.incognito) return;
  if (!isObject(msg) || !("videoId" in msg) || !("genre" in msg)) return;
  session.genres.report(msg.videoId, msg.genre);
  void sendActiveTab(true);
  void sendAudible();
}

/**
 * The popup asks for the status (task 4.7): the app is asked for the
 * site's time too, and the popup gets what is known.
 * @param {unknown} msg
 */
function statusReply(msg) {
  const url = isObject(msg) && "url" in msg ? msg.url : undefined;
  send(getStatusMessage(typeof url === "string" ? url : undefined));
  return {
    connected: session.port !== null,
    appSeenMs: session.lastAppMessageMs,
    status: session.lastStatus,
    off: session.switchedOff,
  };
}

/**
 * What the popup's "Hide this site" asks of the app. Only an extension page
 * may: a content script has a tab.
 * @param {unknown} msg
 * @param {chrome.runtime.MessageSender} sender
 */
function onHideSite(msg, sender) {
  if (sender.tab !== undefined) return;
  const request = popupRequest(msg);
  if (request !== null) send(request);
}

chrome.runtime.onMessage.addListener(
  (/** @type {unknown} */ msg, sender, reply) => {
    const type = messageType(msg);
    if (type === "video") onVideoReport(msg, sender);
    if (type === "genre") onGenreReport(msg, sender);
    if (type === "get_status") reply(statusReply(msg));
    onHideSite(msg, sender);
    return false;
  },
);

connect();
void injectVideoScript();
