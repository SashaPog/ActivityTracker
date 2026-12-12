// @ts-check
// Pure helpers of the service worker (SPEC §7.3), kept apart so Vitest can
// test them without a browser. Nothing here filters or stores anything:
// privacy is enforced in the app (§7.4).

/** Protocol version every message carries as `v`. */
export const PROTOCOL_VERSION = 1;
/** Keepalive period (§7.3). */
export const KEEPALIVE_MS = 20_000;
/** Reconnect backoff after the host disconnects: first and largest wait. */
export const BACKOFF_MIN_MS = 1_000;
export const BACKOFF_MAX_MS = 60_000;

/**
 * The browser name for `hello`, from `navigator.userAgentData.brands`.
 * Brave and Opera brand themselves; Vivaldi does not and reports as Chrome
 * or Chromium.
 * @param {ReadonlyArray<{brand: string}> | undefined} brands
 * @param {boolean} isBrave `navigator.brave` exists
 * @returns {string}
 */
export function detectBrowser(brands, isBrave) {
  if (isBrave) return "brave";
  const names = (brands ?? []).map((b) => b.brand);
  if (names.includes("Microsoft Edge")) return "edge";
  if (names.includes("Brave")) return "brave";
  if (names.some((n) => n.startsWith("Opera"))) return "opera";
  if (names.includes("Vivaldi")) return "vivaldi";
  if (names.includes("Google Chrome")) return "chrome";
  return "chromium";
}

/**
 * The next reconnect wait: doubles up to the maximum.
 * @param {number} current
 * @returns {number}
 */
export function nextBackoff(current) {
  return Math.min(Math.max(current * 2, BACKOFF_MIN_MS), BACKOFF_MAX_MS);
}

/**
 * @param {string} browser
 * @param {string} extVersion
 * @param {boolean} [incognitoAllowed]
 */
export function helloMessage(browser, extVersion, incognitoAllowed) {
  /** @type {{t: "hello", v: number, browser: string, ext_version: string, incognito_allowed?: boolean}} */
  const msg = {
    t: "hello",
    v: PROTOCOL_VERSION,
    browser,
    ext_version: extVersion,
  };
  // Task 4.12: "Allow in Incognito" is on (Settings → Tracking shows it).
  if (incognitoAllowed !== undefined) msg.incognito_allowed = incognitoAllowed;
  return msg;
}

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
 * What a window focus change sends (task 4.7.1). Opening the toolbar popup
 * takes the focus from the browser window (`WINDOW_ID_NONE`), but the popup
 * belongs to its tab, so while a popup is open no `focus_none` is sent: that
 * would record the time as private.
 * @param {number} windowId
 * @param {number} noneId `chrome.windows.WINDOW_ID_NONE`
 * @param {boolean} popupOpen
 * @returns {"tab" | "focus_none" | "nothing"}
 */
export function onFocusAction(windowId, noneId, popupOpen) {
  if (windowId !== noneId) return "tab";
  return popupOpen ? "nothing" : "focus_none";
}

/**
 * The popup's status request: carries the URL of the popup's own tab, so the
 * app names that tab's site (task 4.7.1). It goes only to the local app.
 * @param {string | undefined} url
 */
export function getStatusMessage(url) {
  return url
    ? { t: "get_status", v: PROTOCOL_VERSION, url }
    : { t: "get_status", v: PROTOCOL_VERSION };
}

/** The name of the port the open popup keeps to the background. */
export const POPUP_PORT = "popup";

/** How many `--site-N` colors `tokens.css` has (task 4.6.2). */
export const SITE_COLORS = 10;

/**
 * A site's badge color, 1..SITE_COLORS (`var(--site-N)`): 32-bit FNV-1a
 * over the domain's UTF-16 code units. A copy of `app/src/site/badge.ts`
 * (a test keeps them equal), so a site has one color everywhere.
 * @param {string} domain
 * @returns {number}
 */
export function siteColor(domain) {
  let h = 0x811c9dc5;
  for (let i = 0; i < domain.length; i++) {
    h ^= domain.charCodeAt(i);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return (h % SITE_COLORS) + 1;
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
  return [msg.window_id, msg.tab_id, msg.url, msg.title].join("\u0000");
}

/** @param {number} now */
export function focusNoneMessage(now) {
  return { t: "focus_none", v: PROTOCOL_VERSION, ts: now };
}

/**
 * An incognito window of this profile is focused (task 4.12): no URL, no
 * title, no ids.
 * @param {number} now
 */
export function incognitoMessage(now) {
  return { t: "incognito", v: PROTOCOL_VERSION, ts: now };
}

/**
 * A page whose video was playing but that has not reported for this long is
 * gone (it reports every 5 s while one plays; SPEC §4.2.1).
 */
export const VIDEO_STALE_MS = 15_000;

/**
 * The tabs that were open before the extension started: Chrome runs the
 * manifest's content scripts only in pages loaded afterwards, so `video.js`
 * is run in these too (task 5.4.1). A discarded tab loads again when shown
 * and gets it then.
 * @param {{id?: number | undefined, url?: string | undefined, discarded?: boolean}[]} tabs
 * @returns {number[]}
 */
export function tabsToInject(tabs) {
  return tabs.flatMap((t) =>
    t.id !== undefined && t.discarded !== true && /^https?:/.test(t.url ?? "")
      ? [t.id]
      : [],
  );
}

/** The pages (tab and frame) where a visible video plays (SPEC §4.2.1). */
export class VideoPages {
  /** @type {Map<string, {tabId: number, at: number}>} */
  #pages = new Map();

  /**
   * A report of the content script.
   * @param {number} tabId
   * @param {number} frameId
   * @param {boolean} playing
   * @param {number} now
   */
  report(tabId, frameId, playing, now) {
    const key = `${String(tabId)}:${String(frameId)}`;
    if (playing) this.#pages.set(key, { tabId, at: now });
    else this.#pages.delete(key);
  }

  /** @param {number} tabId a closed tab */
  removeTab(tabId) {
    for (const [key, page] of this.#pages) {
      if (page.tabId === tabId) this.#pages.delete(key);
    }
  }

  /**
   * @param {number} now
   * @returns {boolean}
   */
  playing(now) {
    return this.tabs(now).size > 0;
  }

  /**
   * The tabs they are in.
   * @param {number} now
   * @returns {Set<number>}
   */
  tabs(now) {
    for (const [key, page] of this.#pages) {
      if (now - page.at > VIDEO_STALE_MS) this.#pages.delete(key);
    }
    return new Set([...this.#pages.values()].map((p) => p.tabId));
  }
}

/**
 * Whether a video plays in any visible tab: no URL, title or ids, so
 * incognito tabs count too (SPEC §7.3).
 * @param {boolean} playing
 */
export function videoMessage(playing) {
  return { t: "video", v: PROTOCOL_VERSION, playing };
}

/** @param {number} now */
export function keepaliveMessage(now) {
  return { t: "keepalive", v: PROTOCOL_VERSION, ts: now };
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

/** What the service worker asks a page's `video.js`: is it running? */
export const VIDEO_PING = "video_ping";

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

/**
 * The dev extension's toolbar badge (task 4.9.2): "DEV" on the tokens'
 * `--accent` (a service worker cannot read CSS; a test keeps them equal).
 */
export const DEV_BADGE = { text: "DEV", color: "#5b8cff" };

/** The popup polls the background this often (task 4.7). */
export const POPUP_POLL_MS = 1_000;
/**
 * Without an app message for this long, the popup shows "Tracker not
 * running".
 */
export const APP_STALE_MS = 3_000;

/**
 * "5 h 12 min", "46 min", "45 s" (as the app, SPEC §9.1; minutes, seconds
 * only under a minute). With `seconds` (task 4.7.2) the seconds are added:
 * "46 min 12 s", "5 h 12 min 3 s".
 * @param {number} ms
 * @param {boolean} [seconds]
 * @returns {string}
 */
export function formatDuration(ms, seconds = false) {
  const s = Math.max(0, Math.floor(ms / 1000));
  if (s < 60) return `${String(s)} s`;
  const min = Math.floor(s / 60);
  const h = Math.floor(min / 60);
  const m = min % 60;
  const hm =
    h === 0
      ? `${String(m)} min`
      : m === 0 && !seconds
        ? `${String(h)} h`
        : `${String(h)} h ${String(m)} min`;
  return seconds ? `${hm} ${String(s % 60)} s` : hm;
}

/**
 * @typedef {{domain: string, today_ms: number}} SiteStatus
 * @typedef {{t?: string, tracking?: boolean, paused_until?: number | null,
 *   today_used_ms?: number | null, site?: SiteStatus | null,
 *   app_version?: string | null, show_seconds?: boolean}} AppStatus
 * @typedef {{connected: boolean, appSeenMs: number, status: AppStatus | null}} PopupReply
 * @typedef {{state: "tracking", site: {domain: string, today: string} | null,
 *     usedToday: string | null}
 *   | {state: "paused", title: string}
 *   | {state: "down"}} PopupView
 */

/**
 * What the popup shows (mockup `design-p4-popup.html`). The app counts as
 * not running without a connection or status, or once the popup has been
 * open {@link APP_STALE_MS} without a fresh app message (it asks every
 * {@link POPUP_POLL_MS}).
 * @param {PopupReply | null} reply
 * @param {number} now
 * @param {number} openedMs when the popup opened
 * @returns {PopupView}
 */
export function popupView(reply, now, openedMs) {
  const status = reply?.status ?? null;
  if (!reply || !reply.connected || status === null) return { state: "down" };
  const stale =
    now - openedMs > APP_STALE_MS && now - reply.appSeenMs > APP_STALE_MS;
  if (stale) return { state: "down" };
  if (status.tracking === false) {
    const until = status.paused_until;
    return {
      state: "paused",
      title:
        typeof until === "number"
          ? // Rounded up, as the tray: "1 min left" until the very end.
            `Paused · ${formatDuration(Math.max(1, Math.ceil((until - now) / 60_000)) * 60_000)} left`
          : "Paused until resumed",
    };
  }
  const site = status.site;
  // Seconds tick: the popup asks every second (task 4.7.2).
  const sec = status.show_seconds === true;
  return {
    state: "tracking",
    site: site
      ? { domain: site.domain, today: formatDuration(site.today_ms, sec) }
      : null,
    usedToday:
      typeof status.today_used_ms === "number"
        ? formatDuration(status.today_used_ms, sec)
        : null,
  };
}
