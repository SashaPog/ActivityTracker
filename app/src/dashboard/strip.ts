import type { DayKey, DayStrip, StripBar, StripState, TimeRange } from "../api";
import { STATE_LABELS } from "../format";

const withLabel = (state: StripState) => ({
  state,
  label: STATE_LABELS[state],
});

/** Strip states in legend order, with their labels. */
export const STRIP_STATES: readonly { state: StripState; label: string }[] = (
  ["active", "passive", "afk", "away", "desktop"] as const
).map(withLabel);

/** Live tentative time (task 3.5.1); in the legend only while shown. */
export const PENDING_STATE = withLabel("pending");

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

/** What the cursor points at on a strip. */
export type StripHover =
  | { kind: "bar"; bar: StripBar }
  | { kind: "no_data"; start_ms: number; end_ms: number };

/** Distance from `t` to the bar (0 inside it). */
function distance(b: StripBar, t: number): number {
  if (t < b.start_ms) return b.start_ms - t;
  if (t >= b.end_ms) return t - b.end_ms + 1;
  return 0;
}

/** The exact bar nearest to `t`, or `undefined` if there are none. */
function nearest(bars: readonly StripBar[], t: number): StripBar | undefined {
  let best: StripBar | undefined;
  for (const b of bars) {
    if (best === undefined || distance(b, t) < distance(best, t)) best = b;
  }
  return best;
}

/** Where the cursor is on a strip. */
export interface HoverPoint {
  /** The instant under the cursor (ms). */
  t: number;
  /** How far from a drawn bar a cursor still shows that bar (ms). */
  snapMs: number;
  /** Now (ms): nothing is shown after it. */
  nowMs: number;
}

/**
 * What the tooltip shows for the instant `t` of `at` on a strip: the exact
 * bar under it or, when `t` falls on a drawn (smoothed) bar or within
 * `snapMs` of one, the nearest exact bar; otherwise the no-data stretch
 * around `t`. `null` after `nowMs` (the future of today) or outside the day.
 */
export function hoverAt(
  strip: DayStrip,
  shown: readonly StripBar[],
  at: HoverPoint,
): StripHover | null {
  const { t, snapMs, nowMs } = at;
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

/**
 * The bar a key moves to on a strip, for the keyboard: Left and Right step
 * from `current` (from the ends when there is none yet), Home and End jump to
 * the first and last. `undefined` for any other key, or without bars.
 */
export function barAfterKey(
  bars: readonly StripBar[],
  current: StripBar | null,
  key: string,
): StripBar | undefined {
  const sorted = [...bars].sort((a, b) => a.start_ms - b.start_ms);
  const last = sorted.length - 1;
  const at = current
    ? sorted.findIndex((b) => b.start_ms === current.start_ms)
    : -1;
  const target: Record<string, number> = {
    ArrowRight: at < 0 ? 0 : Math.min(at + 1, last),
    ArrowLeft: at < 0 ? last : Math.max(at - 1, 0),
    Home: 0,
    End: last,
  };
  return key in target ? sorted[target[key] ?? 0] : undefined;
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
const FIT_PAD_MS = 15 * 60_000;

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
const TOOLTIP_GAP_PX = 6;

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

/**
 * The rects of a strip for the chart: the smoothed `shown` bars, and after
 * them, while `strip` is the current day, one plain rect over the future (the
 * hatch of "no data" must not run on after now). `futureIndex` is its place,
 * or -1.
 */
export function chartRects(
  strip: DayStrip,
  shown: readonly StripBar[],
  nowMs: number,
): { rects: StripRect[]; futureIndex: number } {
  const { from_ms, to_ms } = strip.range;
  const rects = stripRects({ ...strip, bars: [...shown] });
  if (nowMs >= to_ms) return { rects, futureIndex: -1 };
  const start = Math.max(nowMs, from_ms);
  rects.push({
    x0: (start - from_ms) / (to_ms - from_ms),
    x1: 1,
    state: "active", // unused: drawn with the track colour
    start_ms: start,
    end_ms: to_ms,
  });
  return { rects, futureIndex: rects.length - 1 };
}

/** Which way a tooltip at `x` of a strip `width` wide grows from its point. */
export function tipAlign(x: number, width: number): "start" | "middle" | "end" {
  if (x < width * 0.15) return "start";
  if (x > width * 0.85) return "end";
  return "middle";
}
