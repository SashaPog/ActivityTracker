/** "3 h 20 min", "12 min", "45 s" (SPEC §9.1). Negative input counts as 0. */
export function formatDuration(ms: number): string {
  const totalS = Math.max(0, Math.floor(ms / 1000));
  if (totalS < 60) return `${totalS} s`;
  const h = Math.floor(totalS / 3600);
  const min = Math.floor((totalS % 3600) / 60);
  return h > 0 ? `${h} h ${min} min` : `${min} min`;
}

/**
 * Each part's share of their sum in whole percent, rounded so the shares add
 * up to exactly 100 (largest remainder). All zeros give all zeros.
 */
export function percentShares(parts: readonly number[]): number[] {
  const clamped = parts.map((p) => Math.max(0, p));
  const total = clamped.reduce((a, b) => a + b, 0);
  if (total === 0) return clamped.map(() => 0);
  const exact = clamped.map((p) => (p * 100) / total);
  const shares = exact.map(Math.floor);
  let left = 100 - shares.reduce((a, b) => a + b, 0);
  const order = exact
    .map((e, i) => ({ i, rem: e - Math.floor(e) }))
    .sort((a, b) => b.rem - a.rem || a.i - b.i);
  for (const { i } of order) {
    if (left === 0) break;
    shares[i] = (shares[i] ?? 0) + 1;
    left--;
  }
  return shares;
}

/**
 * The hint shown next to a day when days do not start at midnight
 * (SPEC §5.2): "Day starts at 04:00". `null` for midnight.
 */
export function dayStartHint(hour: number): string | null {
  if (hour === 0) return null;
  return `Day starts at ${String(hour).padStart(2, "0")}:00`;
}
