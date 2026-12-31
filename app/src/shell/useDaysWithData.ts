import { useEffect, useState } from "react";
import { statsDays, type DayKey } from "../api";

/** The days known to hold something (`true`) or nothing (`false`). */
export type KnownDays = ReadonlyMap<DayKey, boolean>;

/**
 * Which days from `first` to `last` hold anything, with those asked before:
 * a scrolled calendar keeps what it knows. Days not known are not in it.
 */
export function useDaysWithData(first: DayKey, last: DayKey): KnownDays {
  const [known, setKnown] = useState<KnownDays>(new Map());
  useEffect(() => {
    let cancelled = false;
    statsDays({ kind: "days", first, last }).then(
      (r) => {
        if (cancelled) return;
        const more = r.days.map((d) => [d.day, d.used_ms > 0] as const);
        setKnown((before) => new Map([...before, ...more]));
      },
      () => undefined,
    );
    return () => {
      cancelled = true;
    };
  }, [first, last]);
  return known;
}
