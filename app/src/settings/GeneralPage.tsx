import { autostartGet, autostartSet, type Autostart } from "../api";
import { LookCard } from "./LookCard";
import { usePage } from "./pageState";
import { ReportRows } from "./ReportRows";
import { SettingChoice } from "./SettingRows";
import { SwitchRow } from "./SwitchRow";

const OPENS = [
  ["day", "Today"],
  ["week", "This week"],
  ["month", "This month"],
] as const;

const FORMATS = [
  ["24h", "18:30"],
  ["12h", "6:30 PM"],
  ["system", "As in Windows"],
] as const;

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

/** Settings → General: the look, the start, the time and the reports. */
export function GeneralPage() {
  return (
    <>
      <LookCard />
      <section className="card settings-card" aria-label="Start">
        <h2>Start</h2>
        <AutostartRow />
        <SettingChoice
          of="ui.open_kind"
          options={OPENS}
          hint="What you see each time you open the window."
        />
      </section>
      <section className="card settings-card" aria-label="Time and reports">
        <h2>Time and reports</h2>
        <SettingChoice
          of="ui.time_format"
          options={FORMATS}
          hint="For the time of day, not for lengths such as “2 h 15 min”."
        />
        <ReportRows />
      </section>
    </>
  );
}
