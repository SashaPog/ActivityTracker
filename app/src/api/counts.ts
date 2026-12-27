import { call, change } from "./error";
import type { CountList, CountListed, CountPart, Counts } from "./generated";

/** One page: the lists of a part, which works, and what was seen lately. */
export function countsGet(part: CountPart): Promise<Counts> {
  return call("counts_get", { part });
}

/** Turns a list on, and the other off; `null` turns both off. */
export function countsTurn(
  part: CountPart,
  list: CountList | null,
): Promise<void> {
  return change("counts_turn", { part, list });
}

/** Puts an app or a site into a list, or takes it out. */
export function countsChange(changeOf: CountListed): Promise<void> {
  return change("counts_change", { changeOf });
}

/** Puts what was typed into a list: an app's name, or a site's domain. */
export function countsAdd(
  part: CountPart,
  list: CountList,
  name: string,
): Promise<void> {
  return change("counts_add", { part, list, name });
}

/** Whether a background list also hides the past time it keeps out. */
export function countsHidePast(list: CountList, on: boolean): Promise<void> {
  return change("counts_hide_past", { list, on });
}
