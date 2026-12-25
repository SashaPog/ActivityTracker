import { useEffect, useState } from "react";
import { settingsGet, settingsSet } from "../api";

/**
 * The entries shown as one row (task F.1.14), and how to change that. A
 * change that can't be stored is taken back.
 */
export function useOneRow(): {
  oneRow: ReadonlySet<string>;
  setOneRow: (id: string, on: boolean) => void;
} {
  const [ids, setIds] = useState<readonly string[]>([]);
  useEffect(() => {
    let cancelled = false;
    settingsGet().then(
      (s) => {
        if (!cancelled) setIds(s["dashboard.one_row"]);
      },
      () => undefined,
    );
    return () => {
      cancelled = true;
    };
  }, []);
  const setOneRow = (id: string, on: boolean) => {
    // Read again first: the other blocks change the same list.
    settingsGet()
      .then(async (s) => {
        const others = s["dashboard.one_row"].filter((x) => x !== id);
        const next = on ? [...others, id] : others;
        await settingsSet({ "dashboard.one_row": next });
        setIds(next);
      })
      .catch(() => undefined);
  };
  return { oneRow: new Set(ids), setOneRow };
}
