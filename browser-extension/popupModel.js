// @ts-check
// What the popup shows, and the small things only the popup and the dev badge
// need. Pure.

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

/**
 * The dev extension's toolbar badge (task 4.9.2): "DEV" on the tokens'
 * `--accent` (a service worker cannot read CSS; a test keeps them equal).
 */
export const DEV_BADGE = { text: "DEV", color: "#6091ff" };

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
  const hm = hoursMinutes(h, m, seconds);
  return seconds ? `${hm} ${String(s % 60)} s` : hm;
}

/** "46 min", "5 h", "5 h 12 min": a round hour has no minutes, unless seconds follow. */
function hoursMinutes(
  /** @type {number} */ h,
  /** @type {number} */ m,
  /** @type {boolean} */ seconds,
) {
  if (h === 0) return `${String(m)} min`;
  if (m === 0 && !seconds) return `${String(h)} h`;
  return `${String(h)} h ${String(m)} min`;
}

/**
 * @typedef {{domain: string, today_ms: number}} SiteStatus
 * @typedef {{t?: string, tracking?: boolean, paused_until?: number | null,
 *   today_used_ms?: number | null, site?: SiteStatus | null,
 *   app_version?: string | null, show_seconds?: boolean,
 *   private_mode?: boolean}} AppStatus
 * @typedef {{connected: boolean, appSeenMs: number, status: AppStatus | null}} PopupReply
 * @typedef {{state: "tracking", site: {domain: string, today: string} | null,
 *     usedToday: string | null}
 *   | {state: "paused", title: string}
 *   | {state: "private"}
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
    return { state: "paused", title: pausedTitle(status.paused_until, now) };
  }
  if (status.private_mode === true) return { state: "private" };
  return trackingView(status);
}

/** Rounded up, as the tray: "1 min left" until the very end. */
function pausedTitle(
  /** @type {number | null | undefined} */ until,
  /** @type {number} */ now,
) {
  if (typeof until !== "number") return "Paused until resumed";
  const left = Math.max(1, Math.ceil((until - now) / 60_000)) * 60_000;
  return `Paused · ${formatDuration(left)} left`;
}

/** The status of a tracking app; the seconds tick (task 4.7.2). */
function trackingView(/** @type {AppStatus} */ status) {
  const sec = status.show_seconds === true;
  const site = status.site;
  return /** @type {const} */ ({
    state: "tracking",
    site: site
      ? { domain: site.domain, today: formatDuration(site.today_ms, sec) }
      : null,
    usedToday:
      typeof status.today_used_ms === "number"
        ? formatDuration(status.today_used_ms, sec)
        : null,
  });
}

/**
 * The host "Hide this site" would hide: that of a web page, else `null`.
 * @param {string | undefined} url
 */
export function hostOf(url) {
  try {
    const u = new URL(url ?? "");
    return u.protocol === "http:" || u.protocol === "https:"
      ? u.hostname
      : null;
  } catch {
    return null;
  }
}

/** Names that give away what they hide: a copy of the app's (a test keeps them equal). */
export const TELLING = /secret|private|hidden|porn|adult|dating|casino|bet/i;

/**
 * The site's name as "Hide this site" says it: the app's (without
 * subdomains) if it sent one for this host, else the host without "www.".
 * @param {string} host
 * @param {string | null} site the status's `site.domain`
 */
export function siteName(host, site) {
  if (site !== null && (host === site || host.endsWith(`.${site}`)))
    return site;
  return host.replace(/^www\./, "");
}
