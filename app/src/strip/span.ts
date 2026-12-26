/** The part of a day the strips show, in ms. */
export interface Span {
  lo: number;
  hi: number;
}

/** The narrowest zoom (SPEC §9.3). */
export const MIN_SPAN_MS = 5 * 60_000;

/** `span` made wide enough and moved inside `day`. */
export function clampSpan(span: Span, day: Span): Span {
  const whole = day.hi - day.lo;
  const width = Math.min(Math.max(span.hi - span.lo, MIN_SPAN_MS), whole);
  const middle = (span.lo + span.hi) / 2;
  const lo = Math.min(Math.max(middle - width / 2, day.lo), day.hi - width);
  return { lo, hi: lo + width };
}

/** `factor` times as wide, with the instant `at` staying in its place. */
export function zoomAt(
  span: Span,
  day: Span,
  at: number,
  factor: number,
): Span {
  return clampSpan(
    { lo: at - (at - span.lo) * factor, hi: at + (span.hi - at) * factor },
    day,
  );
}

export function pan(span: Span, day: Span, by: number): Span {
  return clampSpan({ lo: span.lo + by, hi: span.hi + by }, day);
}

const TICK_STEPS = [1, 5, 10, 15, 30, 60, 120, 180, 240].map((m) => m * 60_000);
const MOST_TICKS = 14;

/** The instants that get a label, counted from the start of the day. */
export function ticks(span: Span, day: Span): number[] {
  const width = span.hi - span.lo;
  const step = TICK_STEPS.find((s) => width / s <= MOST_TICKS) ?? 14_400_000;
  const found: number[] = [];
  const first = day.lo + Math.ceil((span.lo - day.lo) / step) * step;
  for (let t = first; t <= span.hi; t += step) found.push(t);
  return found;
}

/** The same width, moved so that `t` is a tenth in from the left. */
export function panTo(span: Span, day: Span, t: number): Span {
  return pan(span, day, t - span.lo - (span.hi - span.lo) / 10);
}
