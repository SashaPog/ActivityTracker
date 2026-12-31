import type { Times, Summary } from "../api";
import { STATE_LABELS, percentShares, splitUnits } from "../format";

/** One part of used time: a state with its duration and share. */
export interface UsedPart {
  className: "active" | "passive" | "afk" | "pending";
  label: string;
  ms: number;
  /** Whole percent of used time; the parts' shares add up to 100. */
  pct: number;
  /**
   * `ms` rounded to the shown unit so that the shown parts add up to the
   * shown used time (task 3.5.4).
   */
  shownMs: number;
}

/**
 * The parts of used time (SPEC §8: active + passive + AFK, plus live
 * pending time, task 3.5.1) for a bar and legend. Away and desktop time are
 * not parts. Pending is a part only while there is some. `labels` renames
 * states, e.g. "Played" for games.
 */
export function usedParts(
  t: Pick<Summary | Times, "active_ms" | "passive_ms" | "afk_ms"> & {
    pending_ms?: number;
  },
  labels: { active?: string } = {},
  /** The unit durations are shown in: 1 s on Today, else 1 min. */
  unitMs = 60_000,
): UsedPart[] {
  const pending = t.pending_ms ?? 0;
  const parts: Omit<UsedPart, "pct" | "shownMs">[] = [
    {
      className: "active",
      label: labels.active ?? STATE_LABELS.active,
      ms: t.active_ms,
    },
    { className: "passive", label: STATE_LABELS.passive, ms: t.passive_ms },
    { className: "afk", label: STATE_LABELS.afk, ms: t.afk_ms },
  ];
  if (pending > 0) {
    parts.push({ className: "pending", label: "Pending", ms: pending });
  }
  const shares = percentShares(parts.map((p) => p.ms));
  const shown = splitUnits(
    parts.map((p) => p.ms),
    unitMs,
  );
  return parts.map((p, i) => ({
    ...p,
    pct: shares[i] ?? 0,
    // Under a unit the part shows its seconds, not 0 (SPEC §9.1).
    shownMs: p.ms < unitMs ? p.ms : (shown[i] ?? 0),
  }));
}
