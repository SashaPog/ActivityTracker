import { autostartGet, autostartSet, type Autostart } from "../api";
import { usePage, useSave } from "./pageState";
import { useSettingsStore } from "./SettingsStore";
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

/** Brings "How to read this page" back to the dashboard (DS.2.2). */
function GuideRow() {
  const { settings, change } = useSettingsStore();
  const { error, save } = useSave();
  if (settings === null) return null;
  const shown = settings["ui.guide"];
  return (
    <div className="settings-action">
      <div>
        <span className="settings-label">How to read the dashboard</span>
        <span className="settings-hint">
          {shown
            ? "The short guide is on the dashboard now."
            : "The short guide from the first start."}
        </span>
      </div>
      <button
        type="button"
        className="control"
        disabled={shown}
        onClick={() => {
          save(change({ "ui.guide": true }));
        }}
      >
        Show again
      </button>
      {error && <p className="error">{error}</p>}
    </div>
  );
}

/**
 * Settings → General: "Start with Windows" (task 3.8), the dashboard's
 * "Show seconds" (task 4.10.1) and its guide.
 */
export function GeneralPage() {
  return (
    <section className="card settings-card" aria-label="General">
      <h2>General</h2>
      <AutostartRow />
      <SecondsRow />
      <GuideRow />
    </section>
  );
}
