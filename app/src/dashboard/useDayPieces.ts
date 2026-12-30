import { useCallback, useState } from "react";
import { categoriesGet, statsTimeline, type Timeline } from "../api";
import { useChosen } from "../strip/useChosen";
import { usePage } from "../settings/pageState";
import { useModules } from "../shell/ModulesContext";
import { isOn } from "../shell/modules";

/** How often the day is asked again, as on the Timeline. */
const REFRESH_MS = 10_000;

const nothing = () => Promise.resolve(null);

/** The pieces of the one day on the strip, and the one that was clicked. */
export function useDayPieces(day: string | null) {
  const { chosen, choose, close } = useChosen(day);
  const [changes, setChanges] = useState(0);
  const load = useCallback(
    (): Promise<Timeline | null> =>
      day === null ? nothing() : statsTimeline({ kind: "day", day }),
    [day],
  );
  const { value } = usePage(load, {
    refreshMs: REFRESH_MS,
    reloadOn: changes,
  });
  const { modules } = useModules();
  const categories = usePage(
    isOn(modules, "categories") ? categoriesGet : nothing,
    { reloadOn: changes },
  );
  return {
    pieces: value?.pieces ?? [],
    categories: categories.value,
    chosen,
    choose,
    close,
    done: () => {
      close();
      setChanges((n) => n + 1);
    },
  };
}
