import type {
  Background,
  Block,
  Times,
  Blocks,
  Detail,
  DayStrip,
  Live,
  LiveDay,
  LiveRow,
  Summary,
  TimeRange,
  Top,
  TopEntry,
} from "../api";
import { STATE_LABELS, nowLabelText } from "../format";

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

/** Used time with its tentative part: `used_ms` includes `pending_ms`. */
export interface ShownSummary extends Summary {
  pending_ms: number;
}

export interface ShownBlockTotals extends Times {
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
 * The `untilMs` to query with: the live snapshot's settled point
 * (`settledMs`), or `null` (no cut) without live data or when the range ended
 * before it (a past range never changes, so it is not re-queried every time
 * the settled point moves).
 */
export function queryUntil(
  settledMs: number | null,
  rangeToMs: number | null,
): number | null {
  if (settledMs === null) return null;
  if (rangeToMs !== null && rangeToMs <= settledMs) return null;
  return settledMs;
}

/**
 * Whether a stored result queried with `untilMs` over a range ending at
 * `rangeToMs` and `live` fit together: the stored part ends exactly where the
 * live part starts. When they do not (a flush moved the settled point and the
 * re-query has not returned yet), the caller keeps showing the last combined
 * result, so nothing is counted twice or dropped.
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

/** The days of `live` that start inside `range`. */
export function daysIn(live: Live | null, range: TimeRange): LiveDay[] {
  return (live?.days ?? []).filter((d) => inRange(range, d.range));
}

/** The live days of `range`, as far as their rows go. */
const rowDays = (live: Live | null, range: TimeRange) =>
  (live?.days ?? []).filter((d) => inRange(range, d.range));

/** A top entry's live time over the days of `range`, by its id. */
function liveEntries(
  live: Live | null,
  range: TimeRange,
  block: Block,
): Map<string, LiveRow> {
  const out = new Map<string, LiveRow>();
  for (const d of rowDays(live, range)) {
    for (const r of d.rows) {
      if (r.block !== block) continue;
      const t = out.get(r.key);
      out.set(r.key, t ? addRows(t, r) : r);
    }
  }
  return out;
}

const addRows = (a: LiveRow, b: LiveRow): LiveRow => ({
  ...a,
  used_ms: a.used_ms + b.used_ms,
  active_ms: a.active_ms + b.active_ms,
  afk_ms: a.afk_ms + b.afk_ms,
  current: a.current || b.current,
});

/** An entry with its live time, state by state. */
function addLive(e: TopEntry, r: LiveRow): TopEntry {
  return {
    ...e,
    used_ms: e.used_ms + r.used_ms,
    active_ms: e.active_ms + r.active_ms,
    passive_ms: e.passive_ms + r.used_ms - r.active_ms - r.afk_ms,
    afk_ms: e.afk_ms + r.afk_ms,
  };
}

/**
 * A block's `top` with the live time of its entries added (tasks 4.10,
 * F.1.1; precondition: {@link fitsUntil}), and the domain in front, if
 * listed. The order stays as stored: rows do not jump every second.
 */
export function topWithLive(
  top: Top,
  live: Live | null,
  block: Block,
): { top: Top; current: string | null } {
  const rows = liveEntries(live, top.range, block);
  let current: string | null = null;
  const entries = top.entries.map((e) => {
    const r = rows.get(e.id);
    if (!r) return e;
    if (r.current && e.key.type === "site") current = e.key.domain;
    return addLive(e, r);
  });
  return { top: { ...top, entries }, current };
}

/** What a page or window title row is matched by: its URL, else its title. */
const childName = (c: { url: string | null; title: string | null }) =>
  JSON.stringify(c.url === null ? [null, c.title] : [c.url]);

/**
 * `detail`, the rows below the entry `parent` of a block, with their live
 * time added.
 */
export function detailWithLive(
  detail: Detail,
  live: Live | null,
  of: { block: Block; parent: string },
): Detail {
  const ms = new Map<string, number>();
  for (const d of rowDays(live, detail.range)) {
    for (const c of d.children) {
      if (c.block !== of.block || c.parent !== of.parent) continue;
      ms.set(childName(c), (ms.get(childName(c)) ?? 0) + c.used_ms);
    }
  }
  const entries = detail.entries.map((e) => {
    const more = ms.get(childName(e));
    return more === undefined ? e : { ...e, used_ms: e.used_ms + more };
  });
  return { ...detail, entries };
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
  /** What plays beside the window in front. */
  playing: { watched: boolean; name: string }[];
}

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
    playing: now.playing.map((p) => ({
      watched: p.watched,
      name: p.site ?? nowLabelText(p.label),
    })),
  };
}

/** The row in front, as the dashboard highlights it (task 4.10.4). */
export interface NowRow {
  block: "browser" | "games" | "apps";
  /** `TopEntry.id` of the entry. */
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
