import { ownDays, type RangeKind } from "../range";

/** "in the last 14 days", or "in these 14 days" of an earlier period. */
export const inOwn = (kind: RangeKind, isCurrent: boolean) =>
  isCurrent ? `in the last ${kind}` : `in these ${kind}`;

/** "on this day", "yet this week": ends a sentence that says there is none. */
export function noneWhen(kind: RangeKind, isCurrent: boolean): string {
  if (kind === "day") return isCurrent ? "yet today" : "on this day";
  if (ownDays(kind) !== null) return inOwn(kind, isCurrent);
  return isCurrent ? `yet this ${kind}` : `in this ${kind}`;
}
