import type { DayKey } from "../api";
import { rangeStart, shiftDay } from "../range";

/** A row of the calendar: its ISO week number and its seven days. */
export interface Week {
  number: number;
  days: DayKey[];
}

/** Rows of the calendar: a month never needs more, and its height stays. */
const ROWS = 6;

/** The ISO week of a Monday: the week of its Thursday. */
export function weekNumber(monday: DayKey): number {
  const thursday = new Date(`${monday}T00:00:00Z`);
  thursday.setUTCDate(thursday.getUTCDate() + 3);
  const first = Date.UTC(thursday.getUTCFullYear(), 0, 1);
  return Math.floor((thursday.getTime() - first) / (7 * 86_400_000)) + 1;
}

/** Whether two days are of one month. */
export const sameMonth = (a: DayKey, b: DayKey) =>
  a.slice(0, 7) === b.slice(0, 7);

/** The Monday the calendar starts on to show `day`'s month from its start. */
export const monthTop = (day: DayKey): DayKey =>
  rangeStart(rangeStart(day, "month"), "week");

/** The weeks shown from the Monday `top`. */
export function weeksFrom(top: DayKey): Week[] {
  return Array.from({ length: ROWS }, (_, row) => {
    const monday = shiftDay(top, "week", row);
    const days = Array.from({ length: 7 }, (_, i) =>
      shiftDay(monday, "day", i),
    );
    return { number: weekNumber(monday), days };
  });
}

/**
 * Where a day touches the month before: its first week `above`, the 1st also
 * `before` it, unless it starts the row.
 */
export function monthEdge(day: DayKey): "above" | "corner" | undefined {
  if (Number(day.slice(8)) > 7) return undefined;
  const isFirst = day.endsWith("-01");
  return isFirst && rangeStart(day, "week") !== day ? "corner" : "above";
}

/** "Dec", over the 1st. */
export const monthName = (day: DayKey, locale?: string) =>
  new Intl.DateTimeFormat(locale, { month: "short", timeZone: "UTC" }).format(
    new Date(`${day}T00:00:00Z`),
  );

/** The first day of the month that fills most of the calendar. */
export const monthAt = (top: DayKey): DayKey =>
  rangeStart(shiftDay(top, "day", 17), "month");

/** `top` moved by weeks, never past the start of today's month. */
export function scrolled(
  top: DayKey,
  weeks: number,
  today: DayKey | null,
): DayKey {
  const next = shiftDay(top, "week", weeks);
  const last = today === null ? next : monthTop(today);
  return next > last ? last : next;
}

/**
 * `top` after an arrow: the nearest start of a month that way. Between two
 * months that is the start of the shown one, then whole months follow.
 */
export function turned(top: DayKey, by: 1 | -1): DayKey {
  const month = monthAt(top);
  const start = monthTop(month);
  const onTheWay = by === 1 ? start > top : start < top;
  return onTheWay ? start : monthTop(shiftDay(month, "month", by));
}
