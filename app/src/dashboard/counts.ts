import type { Count, DayKey } from "../api";
import { rangeDays, type RangeKind } from "../range";

const DAY = /^\d{4}-\d{2}-\d{2}$/;

/**
 * Counts for every day of a week or month, those without any and those to
 * come as 0; the hours of one day as they are.
 */
export function rangeCounts(
  counts: Count[],
  kind: RangeKind,
  day: DayKey | null,
): Count[] {
  if (kind === "day" || day === null) return counts;
  const found = new Map(counts.map((c) => [c.label, c.count]));
  return rangeDays(day, kind).map((label) => ({
    label,
    count: found.get(label) ?? 0,
  }));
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
