import type {
  Background,
  Block,
  Days,
  DayTotals,
  DayStrip,
  Live,
  LiveTotals,
  Summary,
  Times,
  TimeRange,
} from "../api";
import {
  daysIn,
  topWithLive,
  type DashboardStats,
  type ShownBlockTotals,
  type ShownStats,
  type ShownSummary,
} from "./live";

/**
 * Stored time plus the live time after the settled point, one part at a
 * time, so each card of the dashboard adds only what it shows. Precondition
 * of all: the stored part fits the live one (`fitsUntil`). Rust aggregates
 * both parts; this only adds them up.
 */

const sum = (
  days: { summary: LiveTotals }[],
  pick: (t: LiveTotals) => number,
) => days.reduce((a, d) => a + pick(d.summary), 0);

/** The summary of `range` with the live time of its days added. */
export function summaryWithLive(s: Summary, live: Live | null): ShownSummary {
  const days = daysIn(live, s.range);
  const active = s.active_ms + sum(days, (t) => t.active_ms);
  const passive = s.passive_ms + sum(days, (t) => t.passive_ms);
  const afk = s.afk_ms + sum(days, (t) => t.afk_ms);
  const pending = sum(days, (t) => t.pending_ms);
  return {
    ...s,
    active_ms: active,
    passive_ms: passive,
    afk_ms: afk,
    pending_ms: pending,
    away_ms: s.away_ms + sum(days, (t) => t.away_ms),
    desktop_ms: s.desktop_ms + sum(days, (t) => t.desktop_ms),
    used_ms: active + passive + afk + pending,
  };
}

/** One block's stored `times` of `range` with the live time of its days. */
export function blockWithLive(
  times: Times,
  where: { block: Block; range: TimeRange },
  live: Live | null,
): ShownBlockTotals {
  const days = daysIn(live, where.range);
  const of = (pick: (t: LiveTotals) => number) =>
    days.reduce((a, d) => a + pick(d.blocks[where.block]), 0);
  const active = times.active_ms + of((t) => t.active_ms);
  const passive = times.passive_ms + of((t) => t.passive_ms);
  const afk = times.afk_ms + of((t) => t.afk_ms);
  const pending = of((t) => t.pending_ms);
  return {
    active_ms: active,
    passive_ms: passive,
    afk_ms: afk,
    pending_ms: pending,
    used_ms: active + passive + afk + pending,
  };
}

/** The day strips of `range` with the live bars of each day after its stored ones. */
export function stripsWithLive(
  strips: DayStrip[],
  range: TimeRange,
  live: Live | null,
): DayStrip[] {
  const days = daysIn(live, range);
  return strips.map((strip) => {
    const d = days.find((x) => x.day === strip.day);
    return d ? { ...strip, bars: [...strip.bars, ...d.bars] } : strip;
  });
}

/** Background time of `bg.range` with the live time of its days. */
export function backgroundWithLive(
  bg: Background,
  live: Live | null,
): Background {
  const days = daysIn(live, bg.range);
  return {
    ...bg,
    watch_ms: days.reduce((a, d) => a + d.background.watch_ms, bg.watch_ms),
    audio_ms: days.reduce((a, d) => a + d.background.audio_ms, bg.audio_ms),
  };
}

/**
 * All of a dashboard's stored stats with the live time added. The cards add
 * their own parts; this whole is what the Rust tests' totals are compared to.
 */
export function withLive(stats: DashboardStats, live: Live | null): ShownStats {
  const { range } = stats.summary;
  const sites = stats.sites ? topWithLive(stats.sites, live, "browser") : null;
  const block = (b: Block) =>
    blockWithLive(stats.blocks[b], { block: b, range }, live);
  return {
    summary: summaryWithLive(stats.summary, live),
    blocks: {
      browser: block("browser"),
      games: block("games"),
      apps: block("apps"),
    },
    strips: stripsWithLive(stats.strips, range, live),
    sites: sites?.top ?? null,
    background: stats.background && backgroundWithLive(stats.background, live),
    currentSite: sites?.current ?? null,
  };
}

/** Each day of a range with its live time, pending counted as active. */
export function daysWithLive(stored: Days, live: Live | null): DayTotals[] {
  return stored.days.map((d) => {
    const mine = daysIn(live, d.range);
    const active = sum(mine, (t) => t.active_ms + t.pending_ms);
    const passive = sum(mine, (t) => t.passive_ms);
    const afk = sum(mine, (t) => t.afk_ms);
    return {
      ...d,
      active_ms: d.active_ms + active,
      passive_ms: d.passive_ms + passive,
      afk_ms: d.afk_ms + afk,
      used_ms: d.used_ms + active + passive + afk,
    };
  });
}
