import { useCallback } from "react";
import type { RangeArg } from "../api";
import { rangeArg } from "../range";
import { usePage } from "../settings/pageState";
import { useDashboardView } from "./DashboardView";

/** How often a card of stored time asks again. */
const REFRESH_MS = 30_000;

/** Nothing is asked until the day is known. */
const never = <T>() => new Promise<T>(() => undefined);

/**
 * What `fetch` gives for the dashboard's range: stored time, asked again
 * every half a minute while it holds today. `fetch` must be one from `api/`.
 */
export function useRangeQuery<T>(fetch: (range: RangeArg) => Promise<T>) {
  const { kind, day, isCurrent } = useDashboardView();
  const load = useCallback(
    () => (day === null ? never<T>() : fetch(rangeArg(kind, day))),
    [fetch, kind, day],
  );
  return usePage(load, { refreshMs: isCurrent ? REFRESH_MS : undefined });
}
