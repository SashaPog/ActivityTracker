import { useEffect } from "react";
import {
  onOverlayChanged,
  overlayGet,
  overlayMoveStart,
  overlaySet,
  type OverlaySettings,
} from "../../api";
import { usePage } from "../../settings/pageState";
import { MainCard } from "./MainCard";
import { SessionRule } from "./SessionRule";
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
      <MainCard
        status={status}
        save={saveSettings}
        error={error}
        onMove={() => {
          save(overlayMoveStart(), setValue);
        }}
      />
      {s.enabled && (
        <>
          <WidgetsCard s={s} widgets={status.widgets} save={saveSettings} />
          <SessionRule status={status} save={saveSettings} />
        </>
      )}
    </>
  );
}
