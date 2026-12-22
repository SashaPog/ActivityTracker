// @ts-check
// Which pages play a visible video (SPEC §4.2.1). Pure.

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

/** What the service worker asks a page's `video.js`: is it running? */
export const VIDEO_PING = "video_ping";
