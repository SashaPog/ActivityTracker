import type { DayKey } from "../api";
import { containsDay, rangeLabel, shiftDay, type RangeKind } from "../range";

const CURRENT: Record<RangeKind, string> = {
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

/**
 * The header's title and the date under it (SPEC §9.1): "Today" over "Wed, 9
 * Dec 2026". A past week or month is its own title, with nothing under it.
 */
export function headerText(
  { day, kind, today }: HeaderRange,
  locale?: string,
): { title: string; sub: string } {
  const label = rangeLabel(day, kind, locale);
  const current = today !== null && containsDay(day, kind, today);
  if (current) return { title: CURRENT[kind], sub: label };
  if (kind === "day") return { title: pastDay(day, today, locale), sub: label };
  return { title: label, sub: "" };
}
