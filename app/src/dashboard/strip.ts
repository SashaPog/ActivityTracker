import type { DayKey, DayStrip, StripState, TimeRange } from "../api";

/** Strip states in legend order, with their labels. */
export const STRIP_STATES: readonly { state: StripState; label: string }[] = [
  { state: "active", label: "Active" },
  { state: "passive", label: "Passive" },
  { state: "afk", label: "AFK" },
  { state: "away", label: "Away" },
  { state: "desktop", label: "Desktop" },
];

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

/** "Mon 7" for a strip row in the week view. */
export function dayLabel(day: DayKey, locale?: string): string {
  const date = new Date(`${day}T00:00:00Z`);
  return new Intl.DateTimeFormat(locale, {
    weekday: "short",
    day: "numeric",
    timeZone: "UTC",
  }).format(date);
}
