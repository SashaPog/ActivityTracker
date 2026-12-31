import { hourText } from "../clock";
import { isOn } from "../shell/modules";
import { useModules } from "../shell/ModulesContext";
import { SettingRow } from "./SettingRow";
import { SettingSwitch } from "./SettingRows";
import { useSetting } from "./useSetting";

const HOURS = Array.from({ length: 24 }, (_, h) => h);

/**
 * When a day starts (which also starts the week), and whether the weekly
 * report is announced (SPEC §9.4).
 */
export function ReportRows() {
  const { name, value, set, error, onReset } = useSetting("day_start_hour");
  const { modules } = useModules();
  if (value === null) return error && <p className="error">{error}</p>;
  return (
    <>
      <SettingRow
        label={name}
        hint="Time before it belongs to the day before. The week starts on Monday at this hour."
        onReset={onReset}
      >
        <select
          className="control"
          aria-label={name}
          value={value}
          onChange={(e) => {
            set(Number(e.target.value));
          }}
        >
          {HOURS.map((h) => (
            <option key={h} value={h}>
              {hourText(h)}
            </option>
          ))}
        </select>
      </SettingRow>
      {error && <p className="error">{error}</p>}
      {isOn(modules, "reports") && (
        <SettingSwitch
          of="report.notify"
          hint="A Windows notification when the app starts or opens after a week ends."
        />
      )}
    </>
  );
}
