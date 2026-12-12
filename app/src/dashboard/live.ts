import type {
  Background,
  BlockTotals,
  Blocks,
  Detail,
  DayStrip,
  Live,
  LiveTotals,
  Summary,
  TimeRange,
  Top,
} from "../api";
import { nowLabelText } from "../format";

/** What the dashboard queries from the database for one range. */
export interface DashboardStats {
  summary: Summary;
  blocks: Blocks;
  /** Day strips: one for a day, seven for a week, none for a month. */
  strips: DayStrip[];
  /** The Browser block's top sites (task 4.6), stored time only. */
  sites?: Top | null;
  background?: Background;
}

/** The query result and the `untilMs` it was cut at (`null`: not cut). */
export interface Queried {
  stats: DashboardStats;
  untilMs: number | null;
}

/** Used time with its tentative part: `used_ms` includes `pending_ms`. */
export interface ShownSummary extends Summary {
  pending_ms: number;
}

export interface ShownBlockTotals extends BlockTotals {
  pending_ms: number;
}

export interface ShownStats {
  summary: ShownSummary;
  blocks: {
    browser: ShownBlockTotals;
    games: ShownBlockTotals;
    apps: ShownBlockTotals;
  };
  strips: DayStrip[];
  /** Top sites with their live time added (task 4.10). */
  sites?: Top | null;
  /** Time in the background layers (task 5.7), live time added. */
  background?: Background;
  /** The listed site in front now, whose row ticks. */
  currentSite?: string | null;
}

/**
 * The `untilMs` to query with: the live snapshot's settled point, or `null`
 * (no cut) without live data or when the range ended before it (a past
 * range never changes, so it is not re-queried every time the settled point
 * moves).
 */
export function queryUntil(
  live: Live | null,
  rangeToMs: number | null,
): number | null {
  if (live === null) return null;
  if (rangeToMs !== null && rangeToMs <= live.settled_ms) return null;
  return live.settled_ms;
}

/**
 * Whether `q` and `live` fit together: the stored part ends exactly where
 * the live part starts. When they do not (a flush moved the settled point
 * and the re-query has not returned yet), the caller keeps showing the
 * last combined result, so nothing is counted twice or dropped.
 */
export function fits(q: Queried, live: Live | null): boolean {
  return fitsUntil(q.untilMs, q.stats.summary.range.to_ms, live);
}

/**
 * {@link fits} for any result queried with `untilMs` over a range ending
 * at `rangeToMs`.
 */
export function fitsUntil(
  untilMs: number | null,
  rangeToMs: number,
  live: Live | null,
): boolean {
  if (live === null) return untilMs === null;
  if (untilMs === live.settled_ms) return true;
  // A range that ended before the settled point holds no live time.
  return untilMs === null && rangeToMs <= live.settled_ms;
}

const inRange = (r: TimeRange, day: TimeRange) =>
  day.from_ms >= r.from_ms && day.from_ms < r.to_ms;

/** A row's live time in the range, and whether it is in front now. */
export interface LiveRowTime {
  ms: number;
  current: boolean;
}

/**
 * Live time per site (`"sites"`) or page (`"pages"`) over the days of
 * `range` (task 4.10), by key.
 */
export function liveRows(
  live: Live | null,
  range: TimeRange,
  which: "sites" | "pages",
): Map<string, LiveRowTime> {
  const out = new Map<string, LiveRowTime>();
  for (const d of live?.days ?? []) {
    if (!inRange(range, d.range)) continue;
    for (const r of d[which]) {
      const t = out.get(r.key) ?? { ms: 0, current: false };
      out.set(r.key, { ms: t.ms + r.used_ms, current: t.current || r.current });
    }
  }
  return out;
}

/**
 * `top` with the live time of its sites added (task 4.10; precondition:
 * {@link fitsUntil}), and the domain in front, if listed. The order stays
 * as stored: rows do not jump every second.
 */
export function topWithLive(
  top: Top,
  live: Live | null,
): { top: Top; current: string | null } {
  const rows = liveRows(live, top.range, "sites");
  let current: string | null = null;
  const entries = top.entries.map((e) => {
    if (e.key.type !== "site") return e;
    const r = rows.get(e.key.domain);
    if (!r) return e;
    if (r.current) current = e.key.domain;
    return { ...e, used_ms: e.used_ms + r.ms };
  });
  return { top: { ...top, entries }, current };
}

/** `detail` with the live time of its pages added, and the URL in front. */
export function detailWithLive(
  detail: Detail,
  live: Live | null,
): { detail: Detail; current: string | null } {
  const rows = liveRows(live, detail.range, "pages");
  let current: string | null = null;
  const entries = detail.entries.map((e) => {
    const r = e.url === null ? undefined : rows.get(e.url);
    if (!r) return e;
    if (r.current) current = e.url;
    return { ...e, used_ms: e.used_ms + r.ms };
  });
  return { detail: { ...detail, entries }, current };
}

function addBlock(b: BlockTotals, l: LiveTotals | null): ShownBlockTotals {
  const pending = l?.pending_ms ?? 0;
  const active = b.active_ms + (l?.active_ms ?? 0);
  const passive = b.passive_ms + (l?.passive_ms ?? 0);
  const afk = b.afk_ms + (l?.afk_ms ?? 0);
  return {
    active_ms: active,
    passive_ms: passive,
    afk_ms: afk,
    pending_ms: pending,
    used_ms: active + passive + afk + pending,
  };
}

/**
 * Stored stats plus the live time of the days in range. Precondition:
 * {@link fits}. Rust aggregates both parts; this only adds them up.
 */
export function withLive(stats: DashboardStats, live: Live | null): ShownStats {
  const range = stats.summary.range;
  const days = (live?.days ?? []).filter((d) => inRange(range, d.range));
  const sum = (pick: (t: LiveTotals) => number) =>
    days.reduce((a, d) => a + pick(d.summary), 0);
  const blockSum = (b: "browser" | "games" | "apps"): LiveTotals | null =>
    days.length === 0
      ? null
      : days.reduce<LiveTotals>(
          (a, d) => ({
            active_ms: a.active_ms + d.blocks[b].active_ms,
            passive_ms: a.passive_ms + d.blocks[b].passive_ms,
            afk_ms: a.afk_ms + d.blocks[b].afk_ms,
            pending_ms: a.pending_ms + d.blocks[b].pending_ms,
            away_ms: 0,
            desktop_ms: 0,
          }),
          {
            active_ms: 0,
            passive_ms: 0,
            afk_ms: 0,
            pending_ms: 0,
            away_ms: 0,
            desktop_ms: 0,
          },
        );

  const s = stats.summary;
  const active = s.active_ms + sum((t) => t.active_ms);
  const passive = s.passive_ms + sum((t) => t.passive_ms);
  const afk = s.afk_ms + sum((t) => t.afk_ms);
  const pending = sum((t) => t.pending_ms);
  const summary: ShownSummary = {
    ...s,
    active_ms: active,
    passive_ms: passive,
    afk_ms: afk,
    pending_ms: pending,
    away_ms: s.away_ms + sum((t) => t.away_ms),
    desktop_ms: s.desktop_ms + sum((t) => t.desktop_ms),
    used_ms: active + passive + afk + pending,
  };
  const { background } = stats;
  const sites = stats.sites ? topWithLive(stats.sites, live) : null;
  const strips = stats.strips.map((strip) => {
    const d = days.find((x) => x.day === strip.day);
    return d ? { ...strip, bars: [...strip.bars, ...d.bars] } : strip;
  });
  return {
    summary,
    blocks: {
      browser: addBlock(stats.blocks.browser, blockSum("browser")),
      games: addBlock(stats.blocks.games, blockSum("games")),
      apps: addBlock(stats.blocks.apps, blockSum("apps")),
    },
    strips,
    sites: sites?.top ?? null,
    background: background && {
      ...background,
      watch_ms: days.reduce(
        (a, d) => a + d.background.watch_ms,
        background.watch_ms,
      ),
      audio_ms: days.reduce(
        (a, d) => a + d.background.audio_ms,
        background.audio_ms,
      ),
    },
    currentSite: sites?.current ?? null,
  };
}

/** The "Now" bar's text parts. */
export interface NowText {
  label: string;
  /** The site after the app ("Google Chrome · youtube.com"), or `null`. */
  site: string | null;
  state: "active" | "passive" | "afk" | "away";
  stateLabel: string;
  /** Time with the same app (or alias, private time, desktop, away). */
  durationMs: number;
  /** "last 40 s pending · no input", or `null`. */
  pendingMs: number | null;
}

const STATE_LABELS = {
  active: "Active",
  passive: "Passive",
  afk: "AFK",
  away: "Away",
} as const;

/** The "Now" bar for `live`, or `null` when nothing is in front. */
export function nowText(live: Live | null): NowText | null {
  const now = live?.now;
  if (!live || !now) return null;
  return {
    label: nowLabelText(now.label),
    site: now.label.type === "app" ? (now.site ?? null) : null,
    state: now.state,
    stateLabel: STATE_LABELS[now.state],
    durationMs: Math.max(0, live.now_ms - now.since_ms),
    pendingMs:
      now.pending_since_ms === null
        ? null
        : Math.max(0, live.now_ms - now.pending_since_ms),
  };
}

/** The row in front, as the dashboard highlights it (task 4.10.4). */
export interface NowRow {
  block: "browser" | "games" | "apps";
  /** `topKeyId` of the entry. */
  key: string;
  /** The page in front (URL), in Detailed. */
  page: string | null;
}

/**
 * The row to highlight: Today's day view only, and nothing for desktop or
 * away. Rust names it (ids only), so it stays put across saves.
 */
export function nowRow(live: Live | null, today: boolean): NowRow | null {
  const row = today ? live?.now?.row : null;
  if (!row) return null;
  return { block: row.block, key: row.key, page: live?.now?.page ?? null };
}
