import type { DayKey } from "../api";
import {
  containsDay,
  ownDays,
  rangeLabel,
  rangeStart,
  shiftDay,
  type RangeKind,
} from "../range";
import { weekNumber } from "./monthWeeks";

const CURRENT: Partial<Record<RangeKind, string>> = {
  day: "Today",
  week: "This week",
  month: "This month",
};

/** The range the header describes. */
export interface HeaderRange {
  day: DayKey;
  kind: RangeKind;
  /** `null` until the current day is known. */
  today: DayKey | null;
}

/** Shows the range of `kind` that holds `day`: the calendar's pick. */
export function pickRange(actions: {
  onKind: (kind: RangeKind) => void;
  onDay: (day: DayKey) => void;
}): (day: DayKey, kind: RangeKind) => void {
  return (day, kind) => {
    actions.onKind(kind);
    actions.onDay(day);
  };
}

/** A past day's title: "Yesterday", else "Fri, 18 Dec". */
function pastDay(day: DayKey, today: DayKey | null, locale?: string): string {
  if (today !== null && day === shiftDay(today, "day", -1)) return "Yesterday";
  return new Intl.DateTimeFormat(locale, {
    weekday: "short",
    day: "numeric",
    month: "short",
    timeZone: "UTC",
  }).format(new Date(`${day}T00:00:00Z`));
}

/** A past week's title: "Last week", else "Week 49". */
function pastWeek(day: DayKey, today: DayKey | null): string {
  if (today !== null && containsDay(day, "week", shiftDay(today, "week", -1)))
    return "Last week";
  return `Week ${String(weekNumber(rangeStart(day, "week")))}`;
}

/** A past month's title: "Last month", else its name, "October". */
function pastMonth(day: DayKey, today: DayKey | null, locale?: string): string {
  if (today !== null && containsDay(day, "month", shiftDay(today, "month", -1)))
    return "Last month";
  return new Intl.DateTimeFormat(locale, {
    month: "long",
    timeZone: "UTC",
  }).format(new Date(`${day}T00:00:00Z`));
}

/**
 * The header's title and the date under it (SPEC §9.1): "Today" over "Wed, 9
 * Dec 2026". Every range has both, so the calendar is always there.
 */
export function headerText(
  { day, kind, today }: HeaderRange,
  locale?: string,
): { title: string; sub: string } {
  const label = rangeLabel(day, kind, locale);
  const current = today !== null && containsDay(day, kind, today);
  if (ownDays(kind) !== null)
    return { title: day === today ? `Last ${kind}` : kind, sub: label };
  if (current) return { title: CURRENT[kind] ?? "", sub: label };
  if (kind === "day") return { title: pastDay(day, today, locale), sub: label };
  if (kind === "week") return { title: pastWeek(day, today), sub: label };
  return { title: pastMonth(day, today, locale), sub: label };
}
