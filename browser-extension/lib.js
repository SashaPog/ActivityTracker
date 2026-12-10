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
 */
export function helloMessage(browser, extVersion) {
  return {
    t: "hello",
    v: PROTOCOL_VERSION,
    browser,
    ext_version: extVersion,
  };
}

/**
 * A `tab` message for the active tab of the focused window, or `null` when
 * the tab has no id or window (should not happen for a real tab).
 * @param {{id?: number, windowId?: number, url?: string, title?: string, audible?: boolean}} tab
 * @param {number} now
 */
export function tabMessage(tab, now) {
  if (tab.id === undefined || tab.windowId === undefined) return null;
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

/** @param {number} now */
export function focusNoneMessage(now) {
  return { t: "focus_none", v: PROTOCOL_VERSION, ts: now };
}

/** @param {number} now */
export function keepaliveMessage(now) {
  return { t: "keepalive", v: PROTOCOL_VERSION, ts: now };
}

/**
 * @param {ReadonlyArray<{id?: number, windowId?: number, url?: string, title?: string}>} tabs
 */
export function audibleMessage(tabs) {
  return {
    t: "audible",
    v: PROTOCOL_VERSION,
    tabs: tabs
      .filter((t) => t.id !== undefined && t.windowId !== undefined)
      .map((t) => ({
        window_id: t.windowId ?? 0,
        tab_id: t.id ?? 0,
        url: t.url ?? "",
        title: t.title ?? "",
      })),
  };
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
