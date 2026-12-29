import type { Played, PlayedRow } from "../../api";
import { ordered, type Order } from "../../shell/order";

export type PlayedView = "order" | "listening" | "watching" | "grouped";

const KINDS = [
  ["listening", "Sound only"],
  ["watching", "On screen"],
] as const;

/** A day's choices; a longer range is grouped by source already. */
export function playedViews(day: boolean) {
  if (!day) return [["grouped", "All"], ...KINDS] as const;
  return [["order", "All"], ...KINDS, ["grouped", "By site and app"]] as const;
}

/** The rows of a view: a day's stretches, or the sums by source. */
export function playedRows(
  played: Played,
  view: PlayedView,
  day: boolean,
  order: Order,
): PlayedRow[] {
  const all = view === "grouped" || !day ? played.sources : played.stretches;
  const shown =
    view === "listening" || view === "watching"
      ? all.filter((r) => r.watching === (view === "watching"))
      : all;
  return ordered(shown, order);
}
