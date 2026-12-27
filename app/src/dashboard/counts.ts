import type { Count } from "../api";
import { shiftDay } from "../range";

const DAY = /^\d{4}-\d{2}-\d{2}$/;

/** Counts by day with the days between that had none; others as they are. */
export function everyDay(counts: Count[]): Count[] {
  if (counts.length === 0 || !DAY.test(counts[0].label)) return counts;
  const last = counts[counts.length - 1].label;
  let day = counts[0].label;
  const found = new Map(counts.map((c) => [c.label, c.count]));
  const all: Count[] = [];
  while (day <= last) {
    all.push({ label: day, count: found.get(day) ?? 0 });
    day = shiftDay(day, "day", 1);
  }
  return all;
}

/** "Dec 16" for a day; an hour's label stays. */
export function barLabel(label: string, locale?: string): string {
  if (!DAY.test(label)) return label;
  return new Intl.DateTimeFormat(locale, {
    month: "short",
    day: "numeric",
    timeZone: "UTC",
  }).format(new Date(`${label}T00:00:00Z`));
}
