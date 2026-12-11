import type { DayKey, DayStrip, StripBar, StripState, TimeRange } from "../api";

/** Strip states in legend order, with their labels. */
export const STRIP_STATES: readonly { state: StripState; label: string }[] = [
  { state: "active", label: "Active" },
  { state: "passive", label: "Passive" },
  { state: "afk", label: "AFK" },
  { state: "away", label: "Away" },
  { state: "desktop", label: "Desktop" },
];

/** Live tentative time (task 3.5.1); in the legend only while shown. */
export const PENDING_STATE: { state: StripState; label: string } = {
  state: "pending",
  label: "Pending",
};

/** A bar placed on a strip: `x0`, `x1` are fractions (0–1) of the day. */
export interface StripRect {
  x0: number;
  x1: number;
  state: StripState;
  start_ms: number;
  end_ms: number;
}

/**
 * The bars of a day as fractions of its width. Bars outside the day are
 * dropped and partial ones clipped (Rust already clips; this keeps the
 * drawing safe whatever it gets).
 */
export function stripRects(strip: DayStrip): StripRect[] {
  const { from_ms, to_ms } = strip.range;
  const len = to_ms - from_ms;
  if (len <= 0) return [];
  const rects: StripRect[] = [];
  for (const b of strip.bars) {
    const start = Math.max(b.start_ms, from_ms);
    const end = Math.min(b.end_ms, to_ms);
    if (end <= start) continue;
    rects.push({
      x0: (start - from_ms) / len,
      x1: (end - from_ms) / len,
      state: b.state,
      start_ms: start,
      end_ms: end,
    });
  }
  return rects;
}

/**
 * Display smoothing (task 3.5.2): gaps shorter than this between bars are
 * closed, so same-state bars join and sampler hiccups do not show as dark
 * slivers. A future Settings task makes it configurable (P.3).
 */
export const DISPLAY_MERGE_GAP_MS = 60_000;
/** Bars shorter than this are absorbed into a touching neighbour. */
export const DISPLAY_MIN_BAR_MS = 60_000;

/** `a[i]`, typed as possibly missing (the tsconfig does not do that). */
const at = <T>(a: readonly T[], i: number): T | undefined => a[i];

/** Joins touching bars of the same state (input in time order). */
function mergeSame(bars: StripBar[]): StripBar[] {
  const out: StripBar[] = [];
  for (const b of bars) {
    const last = at(out, out.length - 1);
    if (last && last.state === b.state && b.start_ms <= last.end_ms) {
      last.end_ms = Math.max(last.end_ms, b.end_ms);
    } else {
      out.push({ ...b });
    }
  }
  return out;
}

const length = (b: StripBar) => b.end_ms - b.start_ms;

/**
 * The bars to draw: a coarser copy of the exact bars (which stay as they are
 * for the tooltip). Gaps under `gapMs` are closed by stretching the earlier
 * bar; then, shortest first, each bar under `minMs` that touches a neighbour
 * is absorbed by its longer touching neighbour. A short bar with no
 * neighbour (alone between no-data stretches) is kept. Live pending bars
 * are never absorbed and absorb nothing, so a short pending tail shows.
 */
export function smoothBars(
  bars: readonly StripBar[],
  gapMs = DISPLAY_MERGE_GAP_MS,
  minMs = DISPLAY_MIN_BAR_MS,
): StripBar[] {
  const closed = [...bars]
    .filter((b) => b.end_ms > b.start_ms)
    .sort((a, b) => a.start_ms - b.start_ms)
    .map((b) => ({ ...b }));
  closed.forEach((cur, i) => {
    const next = at(closed, i + 1);
    if (
      next &&
      next.start_ms > cur.end_ms &&
      next.start_ms - cur.end_ms < gapMs
    ) {
      cur.end_ms = next.start_ms;
    }
  });
  let out = mergeSame(closed);
  for (;;) {
    // The shortest bar under `minMs` with a touching neighbour.
    let pick: { i: number; prev?: StripBar; next?: StripBar } | undefined;
    let pickLen = Infinity;
    for (const [i, b] of out.entries()) {
      if (length(b) >= minMs || length(b) >= pickLen) continue;
      if (b.state === "pending") continue;
      const p = at(out, i - 1);
      const n = at(out, i + 1);
      const touches = (x: StripBar | undefined, edge: number, other: number) =>
        x !== undefined && x.state !== "pending" && edge === other;
      const prev = p && touches(p, p.end_ms, b.start_ms) ? p : undefined;
      const next = n && touches(n, n.start_ms, b.end_ms) ? n : undefined;
      if (!prev && !next) continue;
      pick = { i, prev, next };
      pickLen = length(b);
    }
    if (!pick) return out;
    const { i, prev, next } = pick;
    const b = at(out.splice(i, 1), 0);
    if (!b) return out;
    if (prev && (!next || length(prev) >= length(next))) prev.end_ms = b.end_ms;
    else if (next) next.start_ms = b.start_ms;
    out = mergeSame(out);
  }
}

/** What the cursor points at on a strip. */
export type StripHover =
  | { kind: "bar"; bar: StripBar }
  | { kind: "no_data"; start_ms: number; end_ms: number };

/** Distance from `t` to the bar (0 inside it). */
const distance = (b: StripBar, t: number) =>
  t < b.start_ms ? b.start_ms - t : t >= b.end_ms ? t - b.end_ms + 1 : 0;

/** The exact bar nearest to `t`, or `undefined` if there are none. */
function nearest(bars: readonly StripBar[], t: number): StripBar | undefined {
  let best: StripBar | undefined;
  for (const b of bars) {
    if (best === undefined || distance(b, t) < distance(best, t)) best = b;
  }
  return best;
}

/**
 * What the tooltip shows for instant `t` on a strip: the exact bar under it
 * or, when `t` falls on a drawn (smoothed) bar or within `snapMs` of one,
 * the nearest exact bar; otherwise the no-data stretch around `t`. `null`
 * after `nowMs` (the future of today) or outside the day.
 */
export function hoverAt(
  strip: DayStrip,
  shown: readonly StripBar[],
  t: number,
  snapMs: number,
  nowMs: number,
): StripHover | null {
  const { from_ms, to_ms } = strip.range;
  if (t < from_ms || t >= to_ms || t >= nowMs) return null;
  const drawn = nearest(shown, t);
  if (drawn && distance(drawn, t) <= snapMs) {
    const clamped = Math.min(Math.max(t, drawn.start_ms), drawn.end_ms - 1);
    const exact = nearest(
      strip.bars.filter(
        (b) => b.end_ms > drawn.start_ms && b.start_ms < drawn.end_ms,
      ),
      clamped,
    );
    if (exact) return { kind: "bar", bar: exact };
  }
  let start = from_ms;
  let end = Math.min(to_ms, nowMs);
  for (const b of shown) {
    if (b.end_ms <= t) start = Math.max(start, b.end_ms);
    else if (b.start_ms > t) end = Math.min(end, b.start_ms);
  }
  return { kind: "no_data", start_ms: start, end_ms: end };
}

/** An hour label under a strip, at `x` (fraction of the day). */
export interface HourTick {
  x: number;
  label: string;
}

const HOUR_MS = 3_600_000;

/** "04:00" in the local zone (the zone Rust resolved the day in). */
export function localTime(ms: number): string {
  return new Intl.DateTimeFormat(undefined, {
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
  }).format(ms);
}

/**
 * Labels every `stepHours` from the day's start, plus its end. Positions are
 * real instants, so on a 23- or 25-hour day the labels after the clock
 * change read one hour off the step (as the wall clock does).
 */
export function hourTicks(
  range: TimeRange,
  stepHours = 4,
  format: (ms: number) => string = localTime,
): HourTick[] {
  const len = range.to_ms - range.from_ms;
  if (len <= 0) return [];
  const step = stepHours * HOUR_MS;
  const ticks: HourTick[] = [];
  for (let t = range.from_ms; t < range.to_ms - step / 2; t += step) {
    ticks.push({ x: (t - range.from_ms) / len, label: format(t) });
  }
  ticks.push({ x: 1, label: format(range.to_ms) });
  return ticks;
}

/** States that count as tracked for "Active hours" (away does not). */
const FIT_STATES: ReadonlySet<StripState> = new Set([
  "active",
  "passive",
  "afk",
  "desktop",
  "pending",
]);

/** Padding around the tracked time before rounding out to the hour. */
export const FIT_PAD_MS = 15 * 60_000;

/**
 * "Active hours" (task 4.8): the span from the first to the last tracked
 * minute (any bar but away), padded by {@link FIT_PAD_MS} and rounded out
 * to whole hours from the day start, as offsets (ms) from each day's
 * start. One span for all `days` (the week shares it). `null` when no day
 * has tracked time: show the whole day.
 */
export function fitSpan(
  days: readonly DayStrip[],
): { from: number; to: number } | null {
  let first = Infinity;
  let last = -Infinity;
  let len = 0;
  for (const d of days) {
    const { from_ms, to_ms } = d.range;
    len = Math.max(len, to_ms - from_ms);
    for (const b of d.bars) {
      if (!FIT_STATES.has(b.state) || b.end_ms <= b.start_ms) continue;
      first = Math.min(first, Math.max(b.start_ms, from_ms) - from_ms);
      last = Math.max(last, Math.min(b.end_ms, to_ms) - from_ms);
    }
  }
  if (!(last > first)) return null;
  const from = Math.max(
    0,
    Math.floor((first - FIT_PAD_MS) / HOUR_MS) * HOUR_MS,
  );
  const to = Math.min(len, Math.ceil((last + FIT_PAD_MS) / HOUR_MS) * HOUR_MS);
  return { from, to };
}

/** `strip` shown over `span` (offsets from its day start); bars outside
 * the span are clipped when drawn. `null` keeps the whole day. */
export function fitDay(
  strip: DayStrip,
  span: { from: number; to: number } | null,
): DayStrip {
  if (!span) return strip;
  const { from_ms, to_ms } = strip.range;
  const from = Math.min(to_ms, from_ms + span.from);
  const to = Math.min(to_ms, from_ms + span.to);
  return to > from ? { ...strip, range: { from_ms: from, to_ms: to } } : strip;
}

/**
 * Hours between labels so a span gets about six of them: 1 h up to 6 h,
 * 2 h up to 12 h, 3 h up to 18 h, else 4 h (the whole day).
 */
export function tickStepHours(range: TimeRange): number {
  const hours = (range.to_ms - range.from_ms) / HOUR_MS;
  if (hours <= 6) return 1;
  if (hours <= 12) return 2;
  if (hours <= 18) return 3;
  return 4;
}

/** "Mon 7" for a strip row in the week view. */
export function dayLabel(day: DayKey, locale?: string): string {
  const date = new Date(`${day}T00:00:00Z`);
  return new Intl.DateTimeFormat(locale, {
    weekday: "short",
    day: "numeric",
    timeZone: "UTC",
  }).format(date);
}

/** Space between a strip and its tooltip, in px (`.strip-tooltip`). */
export const TOOLTIP_GAP_PX = 6;

/**
 * Whether a strip's tooltip goes below it: when the space above the strip
 * (down from the bottom of `avoidBottom`, e.g. the legend, or the top of the
 * window) is too small for the tooltip.
 */
export function tooltipBelow(
  stripTop: number,
  avoidBottom: number | undefined,
  tipHeight: number,
): boolean {
  const ceiling = Math.max(avoidBottom ?? 0, 0);
  return stripTop - ceiling < tipHeight + TOOLTIP_GAP_PX;
}
