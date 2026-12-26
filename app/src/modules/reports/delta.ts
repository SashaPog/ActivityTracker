import { formatDuration } from "../../format";

/** How something changed against the week before. */
export function delta(ms: number, before: number): string {
  if (before === 0) return ms === 0 ? "" : "new";
  const change = ms - before;
  const percent = Math.round((change / before) * 100);
  const arrow = change < 0 ? "▼" : "▲";
  const sign = percent >= 0 ? "+" : "";
  return `${arrow} ${formatDuration(Math.abs(change))} (${sign}${String(percent)} %)`;
}
