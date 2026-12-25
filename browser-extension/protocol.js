// @ts-check
// The messages to the app and the protocol constants (SPEC §7.3). Pure:
// Vitest tests them without a browser. Nothing here filters or stores
// anything: privacy is enforced in the app (§7.4).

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
 * The popup's status request: carries the URL of the popup's own tab, so the
 * app names that tab's site (task 4.7.1). It goes only to the local app.
 * @param {string | undefined} url
 */
export function getStatusMessage(url) {
  return url
    ? { t: "get_status", v: PROTOCOL_VERSION, url }
    : { t: "get_status", v: PROTOCOL_VERSION };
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
 * The popup's "Hide this site": the app opens its rule window for `host`. It
 * goes only to the local app.
 * @param {string} host
 */
export function openRuleMessage(host) {
  return { t: "open_rule", v: PROTOCOL_VERSION, host };
}

/**
 * The message to the app for what the popup asks, or `null` for any other
 * message.
 * @param {unknown} msg
 */
export function popupRequest(msg) {
  if (typeof msg !== "object" || msg === null || !("t" in msg)) return null;
  if (msg.t !== "open_rule" || !("host" in msg)) return null;
  return typeof msg.host === "string" ? openRuleMessage(msg.host) : null;
}
