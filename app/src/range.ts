import type { DayKey } from "./api";

/** The span the range picker shows (SPEC §9.1). */
export type RangeKind = "day" | "week" | "month";

const DAY_MS = 86_400_000;

/**
 * DayKeys are calendar dates without a zone. They are handled here as UTC
 * midnights so that date arithmetic never meets a DST change; Rust resolves
 * them to real instants with the local zone and `day_start_hour`.
 */
function toDate(day: DayKey): Date {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(day);
  if (!m) throw new Error("invalid day: expected YYYY-MM-DD");
  return new Date(Date.UTC(Number(m[1]), Number(m[2]) - 1, Number(m[3])));
}

function toKey(d: Date): DayKey {
  const y = String(d.getUTCFullYear()).padStart(4, "0");
  const m = String(d.getUTCMonth() + 1).padStart(2, "0");
  const dd = String(d.getUTCDate()).padStart(2, "0");
  return `${y}-${m}-${dd}`;
}

function addDays(d: Date, n: number): Date {
  return new Date(d.getTime() + n * DAY_MS);
}

/** First day of the range of `kind` containing `day` (weeks start Monday). */
export function rangeStart(day: DayKey, kind: RangeKind): DayKey {
  const d = toDate(day);
  switch (kind) {
    case "day":
      return day;
    case "week":
      return toKey(addDays(d, -((d.getUTCDay() + 6) % 7)));
    case "month":
      return toKey(new Date(Date.UTC(d.getUTCFullYear(), d.getUTCMonth(), 1)));
  }
}

/** Every day of the range of `kind` containing `day`, in order. */
export function rangeDays(day: DayKey, kind: RangeKind): DayKey[] {
  const first = rangeStart(day, kind);
  const days = [first];
  for (
    let next = shiftDay(first, "day", 1);
    rangeStart(next, kind) === first;
    next = shiftDay(next, "day", 1)
  )
    days.push(next);
  return days;
}

/**
 * `day` moved by `delta` ranges of `kind`. Months keep the day of the month,
 * clamped to the month's length (31 Jan + 1 month → 28 Feb).
 */
export function shiftDay(day: DayKey, kind: RangeKind, delta: number): DayKey {
  const d = toDate(day);
  switch (kind) {
    case "day":
      return toKey(addDays(d, delta));
    case "week":
      return toKey(addDays(d, 7 * delta));
    case "month": {
      const first = new Date(
        Date.UTC(d.getUTCFullYear(), d.getUTCMonth() + delta, 1),
      );
      const last = new Date(
        Date.UTC(first.getUTCFullYear(), first.getUTCMonth() + 1, 0),
      ).getUTCDate();
      first.setUTCDate(Math.min(d.getUTCDate(), last));
      return toKey(first);
    }
  }
}

/** Whether the range of `kind` containing `day` also contains `today`. */
export function containsDay(
  day: DayKey,
  kind: RangeKind,
  today: DayKey,
): boolean {
  return rangeStart(day, kind) === rangeStart(today, kind);
}

/** Whether ▶ would move past the range containing `today`. */
export function isAtOrAfter(
  day: DayKey,
  kind: RangeKind,
  today: DayKey,
): boolean {
  return rangeStart(day, kind) >= rangeStart(today, kind);
}

/**
 * The picker's label: "Wed, 9 Dec 2026", "7 Dec – 13 Dec 2026",
 * "December 2026" (wording follows `locale`).
 */
export function rangeLabel(
  day: DayKey,
  kind: RangeKind,
  locale?: string,
): string {
  const fmt = (d: Date, opts: Intl.DateTimeFormatOptions) =>
    new Intl.DateTimeFormat(locale, { ...opts, timeZone: "UTC" }).format(d);
  switch (kind) {
    case "day":
      return fmt(toDate(day), {
        weekday: "short",
        day: "numeric",
        month: "short",
        year: "numeric",
      });
    case "week": {
      const start = toDate(rangeStart(day, "week"));
      const end = addDays(start, 6);
      return `${fmt(start, { day: "numeric", month: "short" })} – ${fmt(end, {
        day: "numeric",
        month: "short",
        year: "numeric",
      })}`;
    }
    case "month":
      return fmt(toDate(day), { month: "long", year: "numeric" });
  }
}
