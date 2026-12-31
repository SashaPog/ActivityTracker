import { useState } from "react";
import { categoriesGet, type TimelinePiece } from "../api";
import { useChosen } from "../strip/useChosen";
import { usePage } from "../settings/pageState";
import { useModules } from "../shell/ModulesContext";
import { isOn } from "../shell/modules";
import { useDayTimeline } from "./useDayTimeline";

const none: TimelinePiece[] = [];

const nothing = () => Promise.resolve(null);

/** The pieces of the one day on the strip, and the one that was clicked. */
export function useDayPieces(day: string | null) {
  const [changes, setChanges] = useState(0);
  const { value } = useDayTimeline(day, changes);
  const pieces = value?.pieces ?? none;
  const { chosen, choose, close } = useChosen(day, pieces);
  const { modules } = useModules();
  const categories = usePage(
    isOn(modules, "categories") ? categoriesGet : nothing,
    { reloadOn: changes },
  );
  return {
    pieces,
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
