import { call } from "./error";

/** A calendar day, `"YYYY-MM-DD"` (SPEC §9.9 `DayKey`). */
export type DayKey = string;

/**
 * A stats range: explicit UTC epoch ms, or the day / week / month containing
 * `day`, resolved in Rust with the local zone and `day_start_hour` (§5.2).
 */
export type RangeArg =
  | { kind: "ms"; from_ms: number; to_ms: number }
  | { kind: "day" | "week" | "month"; day: DayKey };

/** A dashboard block (SPEC §9.2); more arrive with their phases. */
export type Block = "browser" | "games" | "apps";

/** A resolved range `[from_ms, to_ms)` in UTC epoch ms. */
export interface TimeRange {
  from_ms: number;
  to_ms: number;
}

/** `main`-layer totals per state, in ms. */
export interface Summary {
  range: TimeRange;
  active_ms: number;
  passive_ms: number;
  afk_ms: number;
  away_ms: number;
  /**
   * Non-away time without an app (desktop, shell, minimized windows); not in
   * the states above, nor in used time.
   */
  desktop_ms: number;
  /** Used time (SPEC §8): active + passive + AFK. */
  used_ms: number;
}

/**
 * Time in the background layers, in ms (SPEC §3.3, §8): never part of used
 * time, and the two may cover the same time.
 */
export interface Background {
  range: TimeRange;
  /** A window playing beside the one in front. */
  watch_ms: number;
  /** Sound without such a window. */
  audio_ms: number;
}

/** A dashboard block's time per state, in ms. */
export interface BlockTotals {
  /** Active ("played" for games). */
  active_ms: number;
  passive_ms: number;
  afk_ms: number;
  /** Used time: active + passive + AFK ("open" for games). */
  used_ms: number;
}

/** Totals per dashboard block (SPEC §9.2), split by app kind. */
export interface Blocks {
  range: TimeRange;
  browser: BlockTotals;
  games: BlockTotals;
  apps: BlockTotals;
}

/** What a top entry groups. */
export type TopKey =
  | { type: "app"; id: number }
  | { type: "alias"; id: number }
  | { type: "private" }
  /** A registrable domain, or `(browser)` for browser pages (Browser block). */
  | { type: "site"; domain: string }
  /** Browser time without extension data (Browser block). */
  | { type: "no_site" };

export interface TopEntry {
  key: TopKey;
  /** App display name or alias name; `null` for private time. */
  name: string | null;
  /** Lowercase exe name, apps only. */
  exe_name: string | null;
  /** Active ("played" for games). */
  active_ms: number;
  passive_ms: number;
  afk_ms: number;
  /** Used time: active + passive + AFK. */
  used_ms: number;
}

/** A site's page/video, or an app's window title (Detailed, task 4.9). */
export interface DetailEntry {
  /** Page or window title; `null` when none was stored. */
  title: string | null;
  /** Normalized URL, site pages only. */
  url: string | null;
  active_ms: number;
  passive_ms: number;
  afk_ms: number;
  used_ms: number;
}

export interface Detail {
  range: TimeRange;
  entries: DetailEntry[];
  /** All entries before the limit ("show more"). */
  total: number;
}

export interface Top {
  range: TimeRange;
  entries: TopEntry[];
  /** All entries before the limit ("+ N more"). */
  total: number;
}

/**
 * What a strip bar shows. `desktop` is time with no app in front (not used
 * time); time with no segment at all has no bar.
 */
export type StripState =
  | "active"
  | "passive"
  | "afk"
  | "away"
  | "desktop"
  /** Live only: tentative time that may still turn into AFK. */
  | "pending";

/** One strip bar `[start_ms, end_ms)` in UTC epoch ms. */
export interface StripBar {
  start_ms: number;
  end_ms: number;
  state: StripState;
}

/** One day's strip: the full day range and its bars (merged by state). */
export interface DayStrip {
  day: DayKey;
  range: TimeRange;
  bars: StripBar[];
}

export interface Strips {
  range: TimeRange;
  days: DayStrip[];
}

/** Most days `statsStrips` accepts (`MAX_STRIP_DAYS` in Rust). */
export const MAX_STRIP_DAYS = 31;

/**
 * Most entries `statsTop` and `statsBlockDetail` accept (`MAX_TOP_LIMIT` in
 * Rust).
 */
export const MAX_TOP_LIMIT = 500;

/**
 * Stats commands take an optional `untilMs`: only stored time before it is
 * counted (the result's `range` stays whole). The dashboard passes the live
 * snapshot's `settled_ms` and adds the live time after it (task 3.5.1).
 */
function rangeArgs(range: RangeArg, untilMs: number | null | undefined) {
  return untilMs == null ? { range } : { range, untilMs };
}

export function statsSummary(
  range: RangeArg,
  untilMs?: number | null,
): Promise<Summary> {
  return call<Summary>("stats_summary", rangeArgs(range, untilMs));
}

/** Stored background time, at most 10 s old; it has no live part. */
export function statsBackground(range: RangeArg): Promise<Background> {
  return call<Background>("stats_background", { range });
}

export function statsBlocks(
  range: RangeArg,
  untilMs?: number | null,
): Promise<Blocks> {
  return call<Blocks>("stats_blocks", rangeArgs(range, untilMs));
}

/** Top entries of `block`, most used first; `limit` ≤ {@link MAX_TOP_LIMIT}. */
export function statsTop(
  range: RangeArg,
  block: Block,
  limit: number,
  untilMs?: number | null,
): Promise<Top> {
  return call<Top>("stats_top", {
    ...rangeArgs(range, untilMs),
    block,
    limit,
  });
}

/**
 * What the top entry `key` of `block` holds: a site's pages/videos or an
 * app's window titles, most used first; alias and private entries have none.
 */
export function statsBlockDetail(
  range: RangeArg,
  block: Block,
  key: TopKey,
  limit: number,
  untilMs?: number | null,
): Promise<Detail> {
  return call<Detail>("stats_block_detail", {
    ...rangeArgs(range, untilMs),
    block,
    key,
    limit,
  });
}

/** One day strip per day of `range` (at most {@link MAX_STRIP_DAYS}). */
export function statsStrips(
  range: RangeArg,
  untilMs?: number | null,
): Promise<Strips> {
  return call<Strips>("stats_strips", rangeArgs(range, untilMs));
}

/** The day the current moment belongs to, honouring `day_start_hour`. */
export function statsCurrentDay(): Promise<DayKey> {
  return call<DayKey>("stats_current_day");
}
