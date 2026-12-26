import { isOn } from "../shell/modules";
import { useModules } from "../shell/ModulesContext";
import { useSave } from "./pageState";
import { useSettingsStore } from "./SettingsStore";
import { SwitchRow } from "./SwitchRow";

const HOURS = Array.from({ length: 24 }, (_, h) => h);

/**
 * When a day starts (which also starts the week), and whether the weekly
 * report is announced (SPEC §9.4).
 */
export function ReportRows() {
  const { settings, change } = useSettingsStore();
  const { error, save } = useSave();
  const { modules } = useModules();
  // The other rows say why nothing loaded.
  if (settings === null) return null;
  const reports = isOn(modules, "reports");
  return (
    <>
      <label className="settings-row">
        <span>
          <span className="settings-label">A day starts at</span>
          <span className="settings-hint">
            Time before it counts for the day before. The week starts on Monday
            at this hour.
          </span>
        </span>
        <select
          value={settings.day_start_hour}
          onChange={(e) => {
            save(change({ day_start_hour: Number(e.target.value) }));
          }}
        >
          {HOURS.map((h) => (
            <option key={h} value={h}>
              {String(h).padStart(2, "0")}:00
            </option>
          ))}
        </select>
      </label>
      {reports && (
        <SwitchRow
          label="Notify when the weekly report is ready"
          hint="A Windows notification when the app starts or opens after a week ends."
          checked={settings["report.notify"]}
          onChange={(on) => {
            save(change({ "report.notify": on }));
          }}
        />
      )}
      {error && <p className="error">{error}</p>}
    </>
  );
}
