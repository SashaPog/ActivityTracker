// @ts-check
// Which category YouTube gave the videos seen lately. Pure: no `chrome.*`.

/** Enough for the open tabs; the oldest goes first. */
const KEPT = 100;
const MAX_CHARS = 64;
const VIDEO_ID = /^[A-Za-z0-9_-]{6,20}$/;

/**
 * The video a YouTube address shows, or `null`.
 * @param {string} url
 */
export function videoId(url) {
  let parsed;
  try {
    parsed = new URL(url);
  } catch {
    return null;
  }
  if (!/^(www\.|m\.|music\.)?youtube\.com$/.test(parsed.hostname)) return null;
  const short = /^\/shorts\/([^/]+)/.exec(parsed.pathname)?.[1];
  const id =
    parsed.pathname === "/watch" ? parsed.searchParams.get("v") : short;
  return id && VIDEO_ID.test(id) ? id : null;
}

export class Genres {
  /** @type {Map<string, string>} */
  #byVideo = new Map();

  /**
   * @param {unknown} id
   * @param {unknown} genre
   */
  report(id, genre) {
    if (typeof id !== "string" || !VIDEO_ID.test(id)) return;
    if (typeof genre !== "string" || !genre || genre.length > MAX_CHARS) return;
    this.#byVideo.delete(id);
    this.#byVideo.set(id, genre);
    const oldest = this.#byVideo.keys().next().value;
    if (this.#byVideo.size > KEPT && oldest !== undefined) {
      this.#byVideo.delete(oldest);
    }
  }

  /**
   * The genre of the video at `url`, only if it was reported for that video.
   * @param {string} url
   */
  of(url) {
    const id = videoId(url);
    return id ? this.#byVideo.get(id) : undefined;
  }

  /**
   * A focus report: only a `tab` message has an address to tag.
   * @template {object | null} T
   * @param {T} msg
   * @returns {T}
   */
  tagReport(msg) {
    if (!msg || !("url" in msg)) return msg;
    return /** @type {T} */ (this.tag({ ...msg, url: String(msg.url) }));
  }

  /**
   * A tab (of a `tab` or `audible` message) with its genre, if known.
   * @template {{ url: string }} T
   * @param {T} tab
   * @returns {T & { genre?: string }}
   */
  tag(tab) {
    const genre = this.of(tab.url);
    return genre ? { ...tab, genre } : tab;
  }
}
