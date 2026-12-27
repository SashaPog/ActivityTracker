import { useEffect, useState } from "react";
import { statsDays, type DayKey } from "../api";

/**
 * The days of `day`'s month that hold anything; `null` until known, or if it
 * cannot be asked, and then no day is dimmed.
 */
export function useDaysWithData(day: DayKey): Set<DayKey> | null {
  const month = day.slice(0, 7);
  const [found, setFound] = useState<{
    month: string;
    days: Set<DayKey>;
  } | null>(null);
  useEffect(() => {
    let cancelled = false;
    statsDays({ kind: "month", day: `${month}-01` }).then(
      (r) => {
        if (cancelled) return;
        const used = r.days.filter((d) => d.used_ms > 0).map((d) => d.day);
        setFound({ month, days: new Set(used) });
      },
      () => undefined,
    );
    return () => {
      cancelled = true;
    };
  }, [month]);
  return found?.month === month ? found.days : null;
}
