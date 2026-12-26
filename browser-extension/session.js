// @ts-check
// What the service worker knows about its connection to the app, in one
// place, and the one way to send to it. It can stop at any moment; all of
// this is rebuilt by `connect` and the app's `resync`.

import { BACKOFF_MIN_MS } from "./protocol.js";
import { Genres } from "./genres.js";
import { VideoPages } from "./videoPages.js";

export const session = {
  /** @type {chrome.runtime.Port | null} */
  port: null,
  backoff: BACKOFF_MIN_MS,
  /** The last `hello_ack` / `status` from the app, for the popup. */
  /** @type {unknown} */
  lastStatus: null,
  /** When the app last sent anything (ms); 0 = never on this port. */
  lastAppMessageMs: 0,
  /** Open popups (ports named `POPUP_PORT`). */
  popups: 0,
  /** The app switched the Video module off (R.15.5). */
  videoOff: false,
  /** The app said it is switched off (the Browser module), until it is back. */
  switchedOff: false,
  videoPages: new VideoPages(),
  genres: new Genres(),
  /** The last focus report sent on this port (`reportKey`). */
  /** @type {string | null} */
  lastReport: null,
  /** The tabs of the last `audible` sent on this port, as JSON. */
  /** @type {string | null} */
  lastAudible: null,
  /** The last `video` sent on this port. */
  /** @type {boolean | null} */
  lastVideo: null,
};

/** What the last port said and sent is forgotten with the port. */
export function forgetPort() {
  session.port = null;
  session.lastReport = session.lastAudible = session.lastVideo = null;
  session.lastStatus = null;
  session.lastAppMessageMs = 0;
}

/** @param {object} msg */
export function send(msg) {
  if (!session.port) return;
  try {
    session.port.postMessage(msg);
  } catch {
    // The port died; onDisconnect reconnects.
  }
}

/** @param {unknown} v @returns {v is object} */
export function isObject(v) {
  return typeof v === "object" && v !== null;
}

/**
 * The `t` of a message, if it has one.
 * @param {unknown} msg
 * @returns {unknown}
 */
export function messageType(msg) {
  return isObject(msg) && "t" in msg ? msg.t : undefined;
}
