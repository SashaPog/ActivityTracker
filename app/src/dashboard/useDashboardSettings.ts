import { useEffect, useState } from "react";
import { settingsGet } from "../api";

type Layout = "ledger" | "classic";

interface DashboardSettings {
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
