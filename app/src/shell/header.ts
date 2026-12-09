import type { DayKey } from "../api";
import { dayStartHint } from "../format";
import { containsDay, rangeLabel, type RangeKind } from "../range";

const CURRENT: Record<RangeKind, string> = {
  day: "Today",
  week: "This week",
  month: "This month",
};

/**
 * The header's title and subline: "Today" over "Wed, 9 Dec 2026 · day starts
 * at 04:00" for the current range, else the range label as the title with
 * only the hint below. The hint is left out for midnight.
 */
export function headerText(
  day: DayKey,
  kind: RangeKind,
  today: DayKey | null,
  dayStartHour: number | null,
  locale?: string,
): { title: string; sub: string } {
  const label = rangeLabel(day, kind, locale);
  const current = today !== null && containsDay(day, kind, today);
  const hint = dayStartHour === null ? null : dayStartHint(dayStartHour);
  const parts = current ? [label] : [];
  if (hint) parts.push(parts.length > 0 ? hint.toLowerCase() : hint);
  return { title: current ? CURRENT[kind] : label, sub: parts.join(" · ") };
}
