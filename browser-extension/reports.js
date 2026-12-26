// @ts-check
// What the service worker tells the app about the browser: the tab in front,
// the sound, the videos (SPEC §4.2.1, §7.3). Each sends only what changed.

import { injectVideoScript } from "./inject.js";
import {
  audibleMessage,
  focusReport,
  reportKey,
  WINDOW_TYPES,
} from "./report.js";
import { videoMessage } from "./protocol.js";
import { send, session } from "./session.js";
import { VIDEO_STOP } from "./switch.js";
import { VideoPages } from "./videoPages.js";

/**
 * Sends the active tab of the last focused window, or `focus_none`. While a
 * popup is open the window counts as focused: the popup belongs to it.
 * With `onlyChanges` (the periodic check) nothing is sent when the report
 * is the same as the last one.
 * @param {boolean} [onlyChanges]
 */
export async function sendActiveTab(onlyChanges = false) {
  try {
    const win = await chrome.windows.getLastFocused({
      windowTypes: [...WINDOW_TYPES],
    });
    const [tab] =
      win.type === "devtools"
        ? []
        : await chrome.tabs.query({ active: true, windowId: win.id });
    const msg = session.genres.tagReport(
      focusReport(win, tab ?? null, session.popups > 0, Date.now()),
    );
    const key = reportKey(msg);
    if (!msg || (onlyChanges && key === session.lastReport)) return;
    session.lastReport = key;
    send(msg);
  } catch {
    // No windows (browser closing).
  }
}

/**
 * Sends the tabs that play, if they changed. Called on every event that may
 * change them and every 2 s (`FOCUS_CHECK_MS`), so a missed event is made
 * up for without a tab switch (task 5.6.1).
 */
export async function sendAudible() {
  try {
    const tabs = await chrome.tabs.query({ audible: true });
    const videoTabs = session.videoOff
      ? new Set()
      : session.videoPages.tabs(Date.now());
    for (const id of videoTabs) {
      if (tabs.some((t) => t.id === id)) continue;
      // Gone since: the tab's removal is an event of its own.
      const tab = await chrome.tabs.get(id).catch(() => null);
      if (tab) tabs.push(tab);
    }
    const msg = audibleMessage(tabs, videoTabs);
    msg.tabs = msg.tabs.map((t) => session.genres.tag(t));
    const key = JSON.stringify(msg.tabs);
    if (!session.port || key === session.lastAudible) return;
    session.lastAudible = key;
    send(msg);
  } catch {
    // Checked again soon.
  }
}

/** Tells the app when a video starts or stops playing (SPEC §4.2.1). */
export function sendVideo() {
  const playing = !session.videoOff && session.videoPages.playing(Date.now());
  if (playing === session.lastVideo) return;
  session.lastVideo = playing;
  send(videoMessage(playing));
}

/**
 * Follows the Video module of the app: off, the pages stop watching and
 * nothing is reported; on again, they get a new copy of the script.
 * @param {boolean} off
 */
export async function setVideoOff(off) {
  if (off === session.videoOff) return;
  session.videoOff = off;
  if (!off) {
    void injectVideoScript();
    return;
  }
  for (const t of await chrome.tabs.query({})) {
    if (t.id !== undefined) {
      chrome.tabs.sendMessage(t.id, { t: VIDEO_STOP }).catch(() => {});
    }
  }
  session.videoPages = new VideoPages();
  sendVideo();
  void sendAudible();
}
