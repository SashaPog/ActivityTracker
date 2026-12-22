import type {
  Background,
  Times,
  Blocks,
  Detail,
  DayStrip,
  Live,
  LiveDay,
  Summary,
  TimeRange,
  Top,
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

/** A row's live time in the range, and whether it is in front now. */
interface LiveRowTime {
  ms: number;
  current: boolean;
}

/**
 * Live time per site (`"sites"`) or page (`"pages"`) over the days of
 * `range` (task 4.10), by key.
 */
function liveRows(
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
