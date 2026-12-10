import { useEffect, useState } from "react";
import {
  statsBlocks,
  statsStrips,
  statsSummary,
  toApiError,
  type Blocks,
  type DayKey,
  type DayStrip,
  type Summary,
} from "../api";
import type { RangeKind } from "../range";

/** How often a shown range is re-queried while the app is open. */
const REFRESH_MS = 10_000;

export interface DashboardStats {
  summary: Summary;
  blocks: Blocks;
  /** Day strips: one for a day, seven for a week, none for a month. */
  strips: DayStrip[];
}

/**
 * The Compact dashboard's aggregates for the range of `kind` containing
 * `day` (nothing while `day` is `null`), refreshed every
 * {@link REFRESH_MS}. Keeps the previous data while a new range loads.
 */
export function useDashboardStats(
  kind: RangeKind,
  day: DayKey | null,
): { stats: DashboardStats | null; error: string | null } {
  const [stats, setStats] = useState<DashboardStats | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (day === null) return;
    const arg = { kind, day };
    let cancelled = false;
    const load = async () => {
      try {
        const [summary, blocks, strips] = await Promise.all([
          statsSummary(arg),
          statsBlocks(arg),
          kind === "month" ? null : statsStrips(arg),
        ]);
        if (!cancelled) {
          setStats({ summary, blocks, strips: strips?.days ?? [] });
          setError(null);
        }
      } catch (e) {
        if (!cancelled) setError(toApiError(e).message);
      }
    };
    void load();
    const id = setInterval(() => void load(), REFRESH_MS);
    return () => {
      cancelled = true;
      clearInterval(id);
    };
  }, [kind, day]);

  return { stats, error };
}
