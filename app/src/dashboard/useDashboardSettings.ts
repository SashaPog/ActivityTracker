import { useEffect, useState } from "react";
import { settingsGet, settingsSet } from "../api";

export type Layout = "ledger" | "classic";

interface DashboardSettings {
  /** "Show seconds" (task 4.10.1). */
  seconds: boolean;
  /** "How to read this page" still shows. */
  guide: boolean;
  /** The extras are hidden. */
  calm: boolean;
  /** `null` until it is known: nothing of either design is drawn before. */
  layout: Layout | null;
}

/**
 * What the dashboard takes from the settings, read when it opens, and the
 * guide's "Got it" and "How to read this".
 */
export function useDashboardSettings() {
  const [settings, setSettings] = useState<DashboardSettings>({
    seconds: false,
    guide: false,
    calm: true,
    layout: null,
  });
  useEffect(() => {
    let cancelled = false;
    settingsGet().then(
      (s) => {
        if (cancelled) return;
        setSettings({
          seconds: s["dashboard.show_seconds"],
          guide: s["ui.guide"],
          calm: s["ui.calm"],
          layout: s["ui.layout"] === "classic" ? "classic" : "ledger",
        });
      },
      () => {
        if (!cancelled) setSettings((s) => ({ ...s, layout: "ledger" }));
      },
    );
    return () => {
      cancelled = true;
    };
  }, []);
  const setGuide = (guide: boolean) => {
    setSettings((s) => ({ ...s, guide }));
    void settingsSet({ "ui.guide": guide }).catch(() => undefined);
  };
  return { ...settings, setGuide };
}
