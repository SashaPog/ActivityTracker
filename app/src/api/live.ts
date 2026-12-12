import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { call } from "./error";
import type { DayKey, StripBar, TimeRange } from "./stats";

/** The event Rust sends every second while a window is open (task 3.5.1). */
export const LIVE_EVENT = "live";

/** Live time per state in ms; `pending_ms` is tentative used time. */
export interface LiveTotals {
  active_ms: number;
  passive_ms: number;
  afk_ms: number;
  pending_ms: number;
  away_ms: number;
  desktop_ms: number;
}

/**
 * Live used time (incl. pending) of a site (`key`: registrable domain, or
 * `(browser)`) or a page (`key`: normalized URL), task 4.10.
 */
export interface LiveRow {
  key: string;
  used_ms: number;
  /** The site or page in front now: its row ticks. */
  current: boolean;
}

export interface LiveDay {
  day: DayKey;
  range: TimeRange;
  summary: LiveTotals;
  blocks: { browser: LiveTotals; games: LiveTotals; apps: LiveTotals };
  /** Live time in the background layers (task 5.6.1). */
  background: { watch_ms: number; audio_ms: number };
  /** Live strip bars; `pending` ones are tentative. */
  bars: StripBar[];
  /** Browser block sites with live time. */
  sites: LiveRow[];
  /** Their pages; only while Detailed is shown ({@link liveSetDetail}). */
  pages: LiveRow[];
}

/** What is in front, privacy-filtered: names only, never titles. */
export type NowLabel =
  | { type: "app"; name: string }
  | { type: "alias"; name: string }
  | { type: "private" }
  | { type: "desktop" }
  | {
      type: "away";
      reason: "lock" | "sleep" | "shutdown" | "disconnect" | "unknown";
    };

export interface LiveNow {
  label: NowLabel;
  /** With a browser in front: the tab's domain (eTLD+1), never a title or URL. */
  site: string | null;
  state: "active" | "passive" | "afk" | "away";
  since_ms: number;
  /** Start of the shown pending time ("last 40 s pending · no input"). */
  pending_since_ms: number | null;
  /**
   * The dashboard row in front (task 4.10.4): its block and its key as
   * `topKeyId` makes it; `null` for desktop and away.
   */
  row: { block: "browser" | "games" | "apps"; key: string } | null;
  /** The page in front (URL), only while Detailed is shown. */
  page: string | null;
}

/** The `live` event payload. */
export interface Live {
  /**
   * Stored time before this is final: stats are queried with `untilMs` =
   * this and `days` holds the time from it on.
   */
  settled_ms: number;
  now_ms: number;
  days: LiveDay[];
  now: LiveNow | null;
}

/** Calls `onUpdate` with each `live` event; resolves to the unsubscriber. */
export function onLive(onUpdate: (live: Live) => void): Promise<UnlistenFn> {
  return listen<Live>(LIVE_EVENT, (e) => {
    onUpdate(e.payload);
  });
}

/**
 * The `live` payload right now (task 4.10.1), `null` without a tracker:
 * asked for when the window opens or gets the focus.
 */
export function liveNow(): Promise<Live | null> {
  return call<Live | null>("live_now");
}

/**
 * Tells Rust whether the dashboard shows Detailed: only then does the
 * `live` event carry live time per page (task 4.10).
 */
export function liveSetDetail(on: boolean): Promise<undefined> {
  return call<undefined>("live_set_detail", { on });
}
