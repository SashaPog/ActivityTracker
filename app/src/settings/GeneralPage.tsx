import { autostartGet, autostartSet, type Autostart } from "../api";
import { usePage, useSave } from "./pageState";
import { useSettingsStore } from "./SettingsStore";
import { LookCard } from "./LookCard";
import { ReportRows } from "./ReportRows";
import { SwitchRow } from "./SwitchRow";

/** "Start with Windows", or why it is not offered (a dev build). */
function AutostartRow() {
  const { value, setValue, error, save } = usePage<Autostart>(autostartGet);
  const toggle = (on: boolean) => {
    save(autostartSet(on), () => {
      setValue({ available: true, enabled: on });
    });
  };
  return (
    <>
      {value?.available === false && (
        <p className="settings-note">
          Start with Windows is only available in the installed app. Dev builds
          never start with Windows.
        </p>
      )}
      {value?.available === true && (
        <SwitchRow
          label="Start with Windows"
          hint="Starts in the tray, without opening this window."
          checked={value.enabled}
          onChange={toggle}
        />
      )}
      {error && <p className="error">{error}</p>}
    </>
  );
}

/** The dashboard's "Show seconds" (task 4.10.1). */
function SecondsRow() {
  const { settings, change, error: loadError } = useSettingsStore();
  const { error, save } = useSave();
  const shown = error ?? loadError;
  return (
    <>
      {settings !== null && (
        <SwitchRow
          label="Show seconds"
          hint="Every time on the dashboard shows seconds, e.g. “14 min 15 s”. The overlay and the popup have their own switch."
          checked={settings["dashboard.show_seconds"]}
          onChange={(on) => {
            save(change({ "dashboard.show_seconds": on }));
          }}
        />
      )}
      {shown && <p className="error">{shown}</p>}
    </>
  );
}

/**
 * Settings → General: "Start with Windows" (task 3.8) and the dashboard's
 * "Show seconds" (task 4.10.1), under how the dashboard looks.
 */
export function GeneralPage() {
  return (
    <>
      <LookCard />
      <section className="card settings-card" aria-label="Start and display">
        <h2>Start and display</h2>
        <AutostartRow />
        <SecondsRow />
      </section>
      <section className="card settings-card" aria-label="Days and reports">
        <h2>Days and reports</h2>
        <ReportRows />
      </section>
    </>
  );
}
