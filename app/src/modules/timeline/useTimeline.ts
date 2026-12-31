import { categoriesGet, type DayKey } from "../../api";
import { useDayTimeline } from "../../dashboard/useDayTimeline";
import { usePage } from "../../settings/pageState";
import { useModules } from "../../shell/ModulesContext";
import { isOn } from "../../shell/modules";

const noCategories = () => Promise.resolve(null);

/** The day's pieces, and the categories while that module is on. */
export function useTimeline(day: DayKey, changes: number) {
  const timeline = useDayTimeline(day, changes);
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
