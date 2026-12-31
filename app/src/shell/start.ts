import { useEffect, useState } from "react";
import { settingsGet } from "../api";
import { setTimeFormat } from "../clock";
import type { RangeKind } from "../range";

const asKind = (name: string): RangeKind =>
  name === "week" || name === "month" ? name : "day";

/**
 * What the window starts with: the kind of range (`ui.open_kind`) and how
 * times are written. Until both are known (`isReady`) no range is asked for.
 */
export function useStart() {
  const [kind, setKind] = useState<RangeKind>("day");
  const [isReady, setReady] = useState(false);
  useEffect(() => {
    settingsGet()
      .then(async (s) => {
        await setTimeFormat(s["ui.time_format"]);
        setKind(asKind(s["ui.open_kind"]));
      })
      .catch(() => undefined)
      .finally(() => {
        setReady(true);
      });
  }, []);
  return { kind, setKind, isReady };
}
