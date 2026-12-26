import { useCallback } from "react";
import { categoriesGet, statsTimeline, type DayKey } from "../../api";
import { usePage } from "../../settings/pageState";
import { useModules } from "../../shell/ModulesContext";
import { isOn } from "../../shell/modules";

/** How often a day is asked again while it is shown. */
const REFRESH_MS = 10_000;

const noCategories = () => Promise.resolve(null);

/** The day's pieces, and the categories while that module is on. */
export function useTimeline(day: DayKey, changes: number) {
  const load = useCallback(() => statsTimeline({ kind: "day", day }), [day]);
  const timeline = usePage(load, {
    refreshMs: REFRESH_MS,
    reloadOn: changes,
  });
  const { modules } = useModules();
  const on = isOn(modules, "categories");
  const categories = usePage(on ? categoriesGet : noCategories, {
    reloadOn: changes,
  });
  return {
    timeline: timeline.value,
    categories: categories.value,
    error: timeline.error ?? categories.error,
  };
}
