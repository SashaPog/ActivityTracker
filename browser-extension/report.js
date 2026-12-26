// @ts-check
// What the browser reports: the tab in front, the focus, the sound (SPEC §7.3).
// Pure.

import {
  PROTOCOL_VERSION,
  focusNoneMessage,
  incognitoMessage,
} from "./protocol.js";

/**
 * A `tab` message for the active tab of the focused window, or `null` when
 * the tab has no id or window (should not happen for a real tab) or is an
 * incognito tab: its URL and title never leave the browser (task 4.12).
 * @param {{id?: number, windowId?: number, url?: string, title?: string, audible?: boolean, incognito?: boolean}} tab
 * @param {number} now
 */
export function tabMessage(tab, now) {
  if (tab.id === undefined || tab.windowId === undefined || tab.incognito) {
    return null;
  }
  return {
    t: "tab",
    v: PROTOCOL_VERSION,
    ts: now,
    window_id: tab.windowId,
    tab_id: tab.id,
    url: tab.url ?? "",
    title: tab.title ?? "",
    audible: tab.audible ?? false,
  };
}

/**
 * Whether a window focus change is reported (task 4.7.1): the tab or
 * `focus_none` goes out, except when the browser lost the focus to its own
 * toolbar popup (`WINDOW_ID_NONE`): the popup belongs to its tab, and a
 * `focus_none` would record the time as private.
 * @param {number} windowId
 * @param {number} noneId `chrome.windows.WINDOW_ID_NONE`
 * @param {boolean} popupOpen
 * @returns {boolean}
 */
export function focusChangeCounts(windowId, noneId, popupOpen) {
  return windowId !== noneId || !popupOpen;
}

/** How often the focus is checked again (task 4.6.2). */
export const FOCUS_CHECK_MS = 2_000;

/** The window types the extension watches: DevTools too (task 4.6.2). */
export const WINDOW_TYPES = /** @type {const} */ ([
  "normal",
  "popup",
  "devtools",
]);

/**
 * What to report for the last focused window (task 4.6.2). `focus_none`
 * only when no window of this profile is focused and no popup is open:
 * then another app, another profile or an incognito window the extension
 * may not see is in front. A focused incognito window (seen only with
 * "Allow in Incognito") is `incognito`, never its tab (task 4.12). A
 * DevTools window is a browser page, never private time.
 * @param {{id?: number, type?: string, focused: boolean, incognito?: boolean} | null} win
 * @param {{id?: number, windowId?: number, url?: string, title?: string, audible?: boolean, incognito?: boolean} | null} tab
 *   the window's active tab (none for DevTools)
 * @param {boolean} popupOpen
 * @param {number} now
 */
export function focusReport(win, tab, popupOpen, now) {
  if (!win || (!win.focused && !popupOpen)) return focusNoneMessage(now);
  if (win.incognito || tab?.incognito) return incognitoMessage(now);
  if (win.type === "devtools") {
    return {
      t: "tab",
      v: PROTOCOL_VERSION,
      ts: now,
      window_id: win.id ?? -1,
      tab_id: -1,
      // The window title is "DevTools - …", so the title matches (§7.4).
      url: "devtools://devtools",
      title: "DevTools",
      audible: false,
    };
  }
  return tab ? tabMessage(tab, now) : null;
}

/**
 * Identifies a report, so the periodic check sends only changes.
 * @param {{t: string, window_id?: number, tab_id?: number, url?: string, title?: string} | null} msg
 * @returns {string | null}
 */
export function reportKey(msg) {
  if (!msg) return null;
  if (msg.t !== "tab") return msg.t;
  const genre = "genre" in msg ? msg.genre : "";
  return [msg.window_id, msg.tab_id, msg.url, msg.title, genre].join("\u0000");
}

/**
 * The tabs that play (SPEC §3.3): `audible` ones can be heard (Chrome calls
 * a muted tab that plays audible too, so those are not), in `video` ones a
 * video can be seen. Incognito tabs (task 4.12) are left out.
 * @param {ReadonlyArray<{id?: number, windowId?: number, url?: string, title?: string, audible?: boolean, incognito?: boolean, mutedInfo?: {muted: boolean}}>} tabs
 * @param {ReadonlySet<number>} videoTabs
 */
export function audibleMessage(tabs, videoTabs) {
  /** @param {{audible?: boolean, mutedInfo?: {muted: boolean}}} t */
  const heard = (t) => t.audible === true && !t.mutedInfo?.muted;
  return {
    t: "audible",
    v: PROTOCOL_VERSION,
    tabs: tabs
      .filter(
        (t) =>
          t.id !== undefined &&
          t.windowId !== undefined &&
          !t.incognito &&
          (heard(t) || videoTabs.has(t.id)),
      )
      .map((t) => ({
        window_id: t.windowId ?? 0,
        tab_id: t.id ?? 0,
        url: t.url ?? "",
        title: t.title ?? "",
        audible: heard(t),
        video: videoTabs.has(t.id ?? 0),
      })),
  };
}

/**
 * Whether a `tabs.onUpdated` change may alter the `audible` message: the
 * sound itself, or the page of a tab that plays (the next video).
 * @param {{url?: string, title?: string, audible?: boolean, mutedInfo?: object}} change
 * @param {{id?: number, audible?: boolean}} tab
 * @param {ReadonlySet<number>} videoTabs
 */
export function changesAudible(change, tab, videoTabs) {
  const plays = tab.audible === true || videoTabs.has(tab.id ?? -1);
  return (
    change.audible !== undefined ||
    change.mutedInfo !== undefined ||
    (plays && (change.url !== undefined || change.title !== undefined))
  );
}

/**
 * Whether a `tabs.onUpdated` change is one the app cares about.
 * @param {{url?: string, title?: string, audible?: boolean}} change
 */
export function isRelevantChange(change) {
  return (
    change.url !== undefined ||
    change.title !== undefined ||
    change.audible !== undefined
  );
}
