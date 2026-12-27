import { use, useCallback } from "react";
import { categoriesOverview } from "../../api";
import { usePage } from "../../settings/pageState";
import { RangeContext } from "../../shell/RangeContext";

/** This week's time of each category, its own and inside it. */
export function useWeekTimes(rules: unknown): Map<number, number> {
  const day = use(RangeContext)?.range.today ?? null;
  const load = useCallback(
    async () =>
      day === null ? null : categoriesOverview({ kind: "week", day }),
    [day],
  );
  const { value } = usePage(load, { reloadOn: rules });
  return new Map(value?.categories.map((c) => [c.id, c.total_ms]));
}
