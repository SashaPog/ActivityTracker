import { useEffect, useState } from "react";
import { settingsGet } from "../../api";

/** The dashboard's design; Ledger opens the timeline with the Day book. */
export function useLayout(): "ledger" | "classic" | null {
  const [layout, setLayout] = useState<"ledger" | "classic" | null>(null);
  useEffect(() => {
    let cancelled = false;
    const set = (next: "ledger" | "classic") => {
      if (!cancelled) setLayout(next);
    };
    settingsGet().then(
      (s) => {
        set(s["ui.layout"] === "ledger" ? "ledger" : "classic");
      },
      () => {
        set("classic");
      },
    );
    return () => {
      cancelled = true;
    };
  }, []);
  return layout;
}
