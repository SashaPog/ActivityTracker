import { useCallback } from "react";
import { categoriesOverview, type CategoriesPage } from "../../api";
import { once } from "../../dashboard/once";
import { usePage } from "../../settings/pageState";
import { containsDay, rangeArg, type RangeKind } from "../../range";
import type { ShownRange } from "../../shell/RangeContext";

/** How often the overview of the current range is asked again. */
const REFRESH_MS = 30_000;

/** Nothing is asked until the categories are known. */
const never = <T>() => new Promise<T>(() => undefined);

/**
 * The range's time by category; asked again when the rules change, and every
 * half a minute while `current` (the range holds today). Cards that ask
 * together share one ask.
 */
export function useOverview(
  kind: RangeKind,
  day: string,
  rules: CategoriesPage | null,
  current: boolean,
) {
  const load = useCallback(() => {
    if (rules === null) return never<never>();
    const key = `overview:${kind}:${day}:${JSON.stringify(rules)}`;
    return once(key, () => categoriesOverview(rangeArg(kind, day)));
  }, [kind, day, rules]);
  return usePage(load, { refreshMs: current ? REFRESH_MS : undefined });
}

/** `useOverview` of the range the Categories screen shows. */
export function useShownOverview(
  range: ShownRange["range"],
  rules: CategoriesPage,
) {
  const { kind, day, today } = range;
  const current = today === null || containsDay(day, kind, today);
  return useOverview(kind, day, rules, current);
}
