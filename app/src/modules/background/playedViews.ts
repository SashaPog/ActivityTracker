import type { Played, PlayedRow } from "../../api";

export type PlayedView = "order" | "listening" | "watching" | "grouped";

const KINDS = [
  ["listening", "Sound only"],
  ["watching", "On screen"],
] as const;

/** A day's choices; a longer range is grouped by source already. */
export function playedViews(day: boolean) {
  if (!day) return [["grouped", "All"], ...KINDS] as const;
  return [
    ["order", "Newest first"],
    ...KINDS,
    ["grouped", "By site and app"],
  ] as const;
}

/** The rows of a view: a day's stretches, or the sums by source. */
export function playedRows(
  played: Played,
  view: PlayedView,
  day: boolean,
): PlayedRow[] {
  if (view === "grouped" || !day) {
    const sources = played.sources;
    if (view === "grouped") return sources;
    return sources.filter((r) => r.watching === (view === "watching"));
  }
  const newest = [...played.stretches].reverse();
  if (view === "order") return newest;
  return newest.filter((r) => r.watching === (view === "watching"));
}
