import type { BlockTotals, Summary } from "../api";
import { percentShares } from "../format";

/** One part of used time: a state with its duration and share. */
export interface UsedPart {
  className: "active" | "passive" | "afk";
  label: string;
  ms: number;
  /** Whole percent of used time; the parts' shares add up to 100. */
  pct: number;
}

/**
 * The parts of used time (SPEC §8: active + passive + AFK) for a bar and
 * legend. Away and desktop time are not parts. `labels` renames states,
 * e.g. "Played" for games.
 */
export function usedParts(
  t: Pick<Summary | BlockTotals, "active_ms" | "passive_ms" | "afk_ms">,
  labels: { active?: string } = {},
): UsedPart[] {
  const parts = [
    { className: "active", label: labels.active ?? "Active", ms: t.active_ms },
    { className: "passive", label: "Passive", ms: t.passive_ms },
    { className: "afk", label: "AFK", ms: t.afk_ms },
  ] as const;
  const shares = percentShares(parts.map((p) => p.ms));
  return parts.map((p, i) => ({ ...p, pct: shares[i] ?? 0 }));
}
