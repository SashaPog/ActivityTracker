/** The state the lists of Detailed can be narrowed to (task 7.5). */
export type StateOnly = "active" | "passive" | "afk";

/** How many entries are asked for when a state may reorder them. */
export const FILTER_LIMIT = 500;

interface Timed {
  active_ms: number;
  passive_ms: number;
  afk_ms: number;
  used_ms: number;
}

/**
 * The list with only the time in `only`: entries without any are left out,
 * the most of it first. Without a state the list stays as it is.
 */
export function inState<L extends { entries: Timed[] }>(
  list: L,
  only: StateOnly | null | undefined,
): L {
  if (!only) return list;
  const entries: L["entries"] = list.entries
    .map((e) => ({ ...e, used_ms: e[`${only}_ms`] }))
    .filter((e) => e.used_ms > 0)
    .sort((a, b) => b.used_ms - a.used_ms);
  return { ...list, entries, total: entries.length };
}
