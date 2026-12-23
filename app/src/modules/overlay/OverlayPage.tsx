import { useEffect } from "react";
import {
  onOverlayChanged,
  overlayGet,
  overlayMoveStart,
  overlaySet,
  type OverlaySettings,
} from "../../api";
import { SwitchRow } from "../../settings/SwitchRow";
import { usePage } from "../../settings/pageState";
import { LayoutCard } from "./LayoutCard";
import { ShowingCard } from "./ShowingCard";
import { WidgetsCard } from "./WidgetsCard";

/** Settings → Overlay (SPEC §9.7, §9.10). */
export function OverlayPage() {
  const { value: status, setValue, error, save, reload } = usePage(overlayGet);

  useEffect(() => {
    const off = onOverlayChanged(reload);
    return () => {
      void off.then((f) => {
        f();
      });
    };
  }, [reload]);

  if (!status) {
    return error ? <p className="error">{error}</p> : null;
  }
  const s = status.settings;
  const saveSettings = (next: OverlaySettings) => {
    save(overlaySet(next), setValue);
  };

  return (
    <>
      <section className="card settings-card" aria-label="Overlay">
        <h2>Overlay</h2>
        <SwitchRow
          label="Show the overlay"
          hint="Small always-on-top panels over any window. Clicks go through them and they never take focus. Works over windowed and borderless games; exclusive fullscreen is not supported, so switch those games to borderless. Off: no hotkey is registered."
          checked={s.enabled}
          onChange={(enabled) => {
            saveSettings({ ...s, enabled });
          }}
        />
        {error && <p className="error">{error}</p>}
      </section>
      {s.enabled && (
        <>
          <ShowingCard status={status} save={saveSettings} />
          <LayoutCard
            status={status}
            save={saveSettings}
            onMove={() => {
              save(overlayMoveStart(), setValue);
            }}
          />
          <WidgetsCard s={s} widgets={status.widgets} save={saveSettings} />
        </>
      )}
    </>
  );
}
