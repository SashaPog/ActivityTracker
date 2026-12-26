import { useCallback } from "react";
import { categoriesOverview } from "../../api";
import { usePage } from "../../settings/pageState";
import type { RangeKind } from "../../range";

/** How often the overview is asked again while it is shown. */
const REFRESH_MS = 30_000;

/** The range's time by category; asked again when the rules change. */
export function useOverview(kind: RangeKind, day: string, rules: unknown) {
  const load = useCallback(
    () => categoriesOverview({ kind, day }),
    [kind, day],
  );
  return usePage(load, { refreshMs: REFRESH_MS, reloadOn: rules });
}
