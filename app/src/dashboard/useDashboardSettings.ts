import { useEffect, useState } from "react";
import { settingsGet, type Settings } from "../api";

type Layout = "ledger" | "classic";

/** What of the dashboard the user arranged (Settings → Dashboard, P.3). */
export interface Arrangement {
  hidden: readonly string[];
  order: readonly string[];
  /** The big number of a block: all used time, or the active part. */
  number: "used" | "active";
  /** What the day timeline starts with; `last`: as it was left. */
  span: "last" | "day" | "active";
  tall: boolean;
}

export const AS_MADE: Arrangement = {
  hidden: [],
  order: [],
  number: "used",
  span: "last",
  tall: false,
};

function arrangement(s: Settings): Arrangement {
  const span = s["dashboard.strip_span"];
  return {
    hidden: s["dashboard.hidden"],
    order: s["dashboard.order"],
    number: s["dashboard.block_number"] === "active" ? "active" : "used",
    span: span === "day" || span === "active" ? span : "last",
    tall: s["dashboard.strip_height"] === "tall",
  };
}

interface DashboardSettings {
  own: Arrangement;
  /** "Show seconds" (task 4.10.1). */
  seconds: boolean;
  /** The extras are hidden. */
  calm: boolean;
  /** `null` until it is known: nothing of either design is drawn before. */
  layout: Layout | null;
}

/** What the dashboard takes from the settings, read when it opens. */
export function useDashboardSettings() {
  const [settings, setSettings] = useState<DashboardSettings>({
    seconds: false,
    calm: false,
    own: AS_MADE,
    layout: null,
  });
  useEffect(() => {
    let cancelled = false;
    settingsGet().then(
      (s) => {
        if (cancelled) return;
        setSettings({
          seconds: s["dashboard.show_seconds"],
          calm: s["ui.calm"],
          own: arrangement(s),
          layout: s["ui.layout"] === "ledger" ? "ledger" : "classic",
        });
      },
      () => {
        if (!cancelled) setSettings((s) => ({ ...s, layout: "classic" }));
      },
    );
    return () => {
      cancelled = true;
    };
  }, []);
  return settings;
}
