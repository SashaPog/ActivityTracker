import { useCallback } from "react";
import type { RangeArg } from "../api";
import { usePage } from "../settings/pageState";
import { useDashboardView } from "./DashboardView";

/** How often a card of stored time asks again. */
const REFRESH_MS = 30_000;

/** Nothing is asked until the day is known. */
const never = <T>() => new Promise<T>(() => undefined);

/**
 * What `fetch` gives for the dashboard's range: stored time, asked again
 * every half a minute. `fetch` must be one from `api/`.
 */
export function useRangeQuery<T>(fetch: (range: RangeArg) => Promise<T>) {
  const { kind, day } = useDashboardView();
  const load = useCallback(
    () => (day === null ? never<T>() : fetch({ kind, day })),
    [fetch, kind, day],
  );
  return usePage(load, { refreshMs: REFRESH_MS });
}
