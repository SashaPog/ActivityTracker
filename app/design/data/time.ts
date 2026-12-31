import type { DayKey } from "../../src/api";
import type { RangeArg, TimeRange } from "../../src/api/generated";

export const MIN = 60_000;
export const HOUR = 60 * MIN;
const DAY_START_HOUR = 4;

const two = (n: number) => String(n).padStart(2, "0");

function keyOf(date: Date): DayKey {
  const month = two(date.getMonth() + 1);
  return `${String(date.getFullYear())}-${month}-${two(date.getDate())}`;
}

function parts(day: DayKey): [number, number, number] {
  const [y = 1970, m = 1, d = 1] = day.split("-").map(Number);
  return [y, m - 1, d];
}

export function addDays(day: DayKey, n: number): DayKey {
  const [y, m, d] = parts(day);
  return keyOf(new Date(y, m, d + n));
}

export function dayStart(day: DayKey): number {
  const [y, m, d] = parts(day);
  return new Date(y, m, d, DAY_START_HOUR).getTime();
}

export function dayOf(ms: number): DayKey {
  return keyOf(new Date(ms - DAY_START_HOUR * HOUR));
}

/** 0 is Monday. */
export function weekday(day: DayKey): number {
  const [y, m, d] = parts(day);
  return (new Date(y, m, d).getDay() + 6) % 7;
}

export function mondayOf(day: DayKey): DayKey {
  return addDays(day, -weekday(day));
}

function monthDays(day: DayKey): [DayKey, DayKey] {
  const [y, m] = parts(day);
  return [keyOf(new Date(y, m, 1)), keyOf(new Date(y, m + 1, 1))];
}

/** The range Custom; not in the app's types until P.5 is built. */
type Own = { kind: "days"; first: DayKey; last: DayKey };

function daysBounds(range: Exclude<RangeArg, { kind: "ms" }> | Own) {
  if (range.kind === "days")
    return [range.first, addDays(range.last, 1)] as const;
  if (range.kind === "day") return [range.day, addDays(range.day, 1)] as const;
  if (range.kind === "month") return monthDays(range.day);
  const monday = mondayOf(range.day);
  return [monday, addDays(monday, 7)] as const;
}

export function resolve(range: RangeArg | Own): TimeRange {
  if (range.kind === "ms") {
    return { from_ms: range.from_ms, to_ms: range.to_ms };
  }
  const [from, to] = daysBounds(range);
  return { from_ms: dayStart(from), to_ms: dayStart(to) };
}

/** The days a range touches, oldest first. */
export function daysIn(range: TimeRange): DayKey[] {
  const days: DayKey[] = [];
  let day = dayOf(range.from_ms);
  while (dayStart(day) < range.to_ms) {
    days.push(day);
    day = addDays(day, 1);
  }
  return days;
}
