import type { RangeKind } from "../range";

/** "on this day", "yet this week": ends a sentence that says there is none. */
export function noneWhen(kind: RangeKind, isCurrent: boolean): string {
  if (kind === "day") return isCurrent ? "yet today" : "on this day";
  return isCurrent ? `yet this ${kind}` : `in this ${kind}`;
}
