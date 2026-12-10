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
export type Block = "apps";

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
   * the states above, nor in used or tracked time.
   */
  desktop_ms: number;
  /** Active + passive. */
  used_ms: number;
  /** Active + passive + AFK. */
  tracked_ms: number;
}

/** A dashboard block's totals, in ms. */
export interface BlockTotals {
  /** Active + passive. */
  used_ms: number;
  /** Active only ("played" for games). */
  active_ms: number;
  /** Active + passive + AFK. */
  open_ms: number;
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
  | { type: "private" };

export interface TopEntry {
  key: TopKey;
  /** App display name or alias name; `null` for private time. */
  name: string | null;
  /** Lowercase exe name, apps only. */
  exe_name: string | null;
  /** Active + passive. */
  used_ms: number;
  /** Active only ("played" for games). */
  active_ms: number;
  /** Active + passive + AFK. */
  open_ms: number;
}

export interface Top {
  range: TimeRange;
  entries: TopEntry[];
}

/**
 * What a strip bar shows. `desktop` is time with no app in front (not used
 * time); time with no segment at all has no bar.
 */
export type StripState = "active" | "passive" | "afk" | "away" | "desktop";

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

/** Most entries `statsTop` accepts (`MAX_TOP_LIMIT` in Rust). */
export const MAX_TOP_LIMIT = 100;

export function statsSummary(range: RangeArg): Promise<Summary> {
  return call<Summary>("stats_summary", { range });
}

export function statsBlocks(range: RangeArg): Promise<Blocks> {
  return call<Blocks>("stats_blocks", { range });
}

/** Top entries of `block`, most used first; `limit` ≤ {@link MAX_TOP_LIMIT}. */
export function statsTop(
  range: RangeArg,
  block: Block,
  limit: number,
): Promise<Top> {
  return call<Top>("stats_top", { range, block, limit });
}

/** One day strip per day of `range` (at most {@link MAX_STRIP_DAYS}). */
export function statsStrips(range: RangeArg): Promise<Strips> {
  return call<Strips>("stats_strips", { range });
}

/** The day the current moment belongs to, honouring `day_start_hour`. */
export function statsCurrentDay(): Promise<DayKey> {
  return call<DayKey>("stats_current_day");
}
