import { call } from "./error";
import type {
  Background,
  Block,
  Blocks,
  Detail,
  RangeArg,
  Strips,
  Summary,
  Top,
  TopKey,
} from "./generated";

/** A calendar day, `"YYYY-MM-DD"` (SPEC §9.9 `DayKey`). */
export type DayKey = string;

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

export function statsBackground(
  range: RangeArg,
  untilMs?: number | null,
): Promise<Background> {
  return call<Background>("stats_background", rangeArgs(range, untilMs));
}

export function statsBlocks(
  range: RangeArg,
  untilMs?: number | null,
): Promise<Blocks> {
  return call<Blocks>("stats_blocks", rangeArgs(range, untilMs));
}

/**
 * The same for a command that takes a query object: its fields are not
 * renamed by Tauri, so they are written as Rust has them.
 */
function queryOf(range: RangeArg, untilMs: number | null | undefined) {
  return untilMs == null ? { range } : { range, until_ms: untilMs };
}

/** Top entries of `block`, most used first; `limit` ≤ {@link MAX_TOP_LIMIT}. */
export function statsTop(
  range: RangeArg,
  block: Block,
  limit: number,
  untilMs?: number | null,
): Promise<Top> {
  return call<Top>("stats_top", {
    query: { ...queryOf(range, untilMs), block, limit },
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
    query: { ...queryOf(range, untilMs), block, key, limit },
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
