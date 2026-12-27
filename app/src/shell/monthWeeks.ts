import type { DayKey } from "../api";
import { rangeStart, shiftDay } from "../range";

/** A row of the calendar: its ISO week number and its seven days. */
export interface Week {
  number: number;
  days: DayKey[];
}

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

/** The weeks, from Monday, that hold a day of `day`'s month. */
export function monthWeeks(day: DayKey): Week[] {
  const weeks: Week[] = [];
  let monday = rangeStart(`${day.slice(0, 7)}-01`, "week");
  do {
    const days = Array.from({ length: 7 }, (_, i) =>
      shiftDay(monday, "day", i),
    );
    weeks.push({ number: weekNumber(monday), days });
    monday = shiftDay(monday, "week", 1);
  } while (sameMonth(monday, day));
  return weeks;
}
