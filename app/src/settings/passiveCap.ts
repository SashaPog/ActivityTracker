/** The largest passive limit, in hours (SPEC §4.2.1). */
export const MAX_PASSIVE_CAP_H = 24;

/** A typed passive limit as whole hours 1–24; `null` while not a number. */
export function clampPassiveCap(value: number): number | null {
  if (!Number.isFinite(value) || value < 1) return null;
  return Math.min(MAX_PASSIVE_CAP_H, Math.floor(value));
}
