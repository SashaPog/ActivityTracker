import { isOn } from "../shell/modules";
import { useModules } from "../shell/ModulesContext";
import { useSave } from "./pageState";
import { SettingRow } from "./SettingRow";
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
      <SettingRow
        label="The day starts at"
        hint="Time before it belongs to the day before. The week starts on Monday at this hour."
      >
        <select
          className="control"
          aria-label="The day starts at"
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
      </SettingRow>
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
