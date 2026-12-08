/** "3 h 20 min", "12 min", "45 s" (SPEC §9.1). Negative input counts as 0. */
export function formatDuration(ms: number): string {
  const totalS = Math.max(0, Math.floor(ms / 1000));
  if (totalS < 60) return `${totalS} s`;
  const h = Math.floor(totalS / 3600);
  const min = Math.floor((totalS % 3600) / 60);
  return h > 0 ? `${h} h ${min} min` : `${min} min`;
}
