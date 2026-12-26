import { call } from "./error";
import type {
  Background,
  Block,
  Blocks,
  Days,
  Detail,
  DetailQuery,
  Focus,
  GameSessions,
  Heatmap,
  Played,
  Report,
  Switches,
  Rail,
  RangeArg,
  Strips,
  Summary,
  Timeline,
  Top,
} from "./generated";

/** A calendar day, `"YYYY-MM-DD"` (SPEC §9.9 `DayKey`). */
export type DayKey = string;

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
  return call("stats_summary", rangeArgs(range, untilMs));
}

export function statsBackground(
  range: RangeArg,
  untilMs?: number | null,
): Promise<Background> {
  return call("stats_background", rangeArgs(range, untilMs));
}

export function statsBlocks(
  range: RangeArg,
  untilMs?: number | null,
): Promise<Blocks> {
  return call("stats_blocks", rangeArgs(range, untilMs));
}

/** Top entries of `block`, most used first; `limit` is at most 500. */
export function statsTop(
  range: RangeArg,
  block: Block,
  limit: number,
  untilMs?: number | null,
): Promise<Top> {
  // The fields of a query object are not renamed by Tauri: `until_ms`.
  return call("stats_top", {
    query: { range, until_ms: untilMs ?? null, block, limit },
  });
}

/**
 * What the top entry `key` of `block` holds: a site's pages/videos or an
 * app's window titles, most used first; alias and private entries have none.
 */
export function statsBlockDetail(query: DetailQuery): Promise<Detail> {
  return call("stats_block_detail", { query });
}

/** One day strip per day of `range` (at most 31). */
export function statsStrips(
  range: RangeArg,
  untilMs?: number | null,
): Promise<Strips> {
  return call("stats_strips", rangeArgs(range, untilMs));
}

/** The day the current moment belongs to, honouring `day_start_hour`. */
export function statsRail(
  range: RangeArg,
  untilMs?: number | null,
): Promise<Rail> {
  return call("stats_rail", rangeArgs(range, untilMs));
}

export function statsDays(
  range: RangeArg,
  untilMs?: number | null,
): Promise<Days> {
  return call("stats_days", rangeArgs(range, untilMs));
}

export function statsCurrentDay(): Promise<DayKey> {
  return call("stats_current_day");
}

/** The segments of a day with their names, every layer. */
export function statsTimeline(range: RangeArg): Promise<Timeline> {
  return call("stats_timeline", { range });
}

export function statsFocus(range: RangeArg): Promise<Focus> {
  return call("stats_focus", { range });
}

export function statsSwitches(range: RangeArg): Promise<Switches> {
  return call("stats_switches", { range });
}

export function statsHeatmap(range: RangeArg): Promise<Heatmap> {
  return call("stats_heatmap", { range });
}

export function statsGameSessions(range: RangeArg): Promise<GameSessions> {
  return call("stats_game_sessions", { range });
}

export function statsPlayed(range: RangeArg): Promise<Played> {
  return call("stats_played", { range });
}

/** The weekly report of `week`'s week; `null`: the last finished one. */
export function reportGet(
  week: DayKey | null,
  detailed: boolean,
): Promise<Report> {
  return call("report_get", { week, detailed });
}
