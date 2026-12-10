import type {
  BlockTotals,
  Blocks,
  DayStrip,
  Live,
  LiveTotals,
  Summary,
  TimeRange,
} from "../api";

/** What the dashboard queries from the database for one range. */
export interface DashboardStats {
  summary: Summary;
  blocks: Blocks;
  /** Day strips: one for a day, seven for a week, none for a month. */
  strips: DayStrip[];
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
  if (live === null) return q.untilMs === null;
  if (q.untilMs === live.settled_ms) return true;
  // A range that ended before the settled point holds no live time.
  return q.untilMs === null && q.stats.summary.range.to_ms <= live.settled_ms;
}

const inRange = (r: TimeRange, day: TimeRange) =>
  day.from_ms >= r.from_ms && day.from_ms < r.to_ms;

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
  };
}

/** The "Now" bar's text parts. */
export interface NowText {
  label: string;
  state: "active" | "passive" | "afk" | "away";
  stateLabel: string;
  /** Time with the same app (or alias, private time, desktop, away). */
  durationMs: number;
  /** "last 40 s pending · no input", or `null`. */
  pendingMs: number | null;
}

const AWAY_LABELS = {
  lock: "Locked",
  sleep: "Asleep",
  shutdown: "Shut down",
  disconnect: "Disconnected",
  unknown: "Away",
} as const;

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
  const l = now.label;
  const label =
    l.type === "app" || l.type === "alias"
      ? l.name
      : l.type === "private"
        ? "Private time"
        : l.type === "desktop"
          ? "Desktop"
          : AWAY_LABELS[l.reason];
  return {
    label,
    state: now.state,
    stateLabel: STATE_LABELS[now.state],
    durationMs: Math.max(0, live.now_ms - now.since_ms),
    pendingMs:
      now.pending_since_ms === null
        ? null
        : Math.max(0, live.now_ms - now.pending_since_ms),
  };
}
