import { formatDuration } from "../../format";

/** How something changed against the week before: by how much, and in %. */
export function delta(
  ms: number,
  before: number,
): { amount: string; percent: string } {
  if (before === 0) return { amount: ms === 0 ? "" : "new", percent: "" };
  const change = ms - before;
  const percent = Math.round((change / before) * 100);
  const arrow = change < 0 ? "▼" : "▲";
  const sign = percent >= 0 ? "+" : "";
  return {
    amount: `${arrow} ${formatDuration(Math.abs(change))}`,
    percent: `${sign}${String(percent)}\u00a0%`,
  };
}

/** Whether a change is one to be glad of, for its color. */
export function deltaTone(
  ms: number,
  before: number,
  lessIsBetter = false,
): "good" | "bad" | "flat" {
  // Under 3 % says nothing.
  if (before === 0 || Math.abs(ms - before) < before * 0.03) return "flat";
  return ms > before !== lessIsBetter ? "good" : "bad";
}
