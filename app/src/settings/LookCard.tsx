import { setMotion } from "../shell/motion";
import { Segmented } from "../shell/Segmented";
import { useSave } from "./pageState";
import { useSettingsStore } from "./SettingsStore";
import { SettingRow } from "./SettingRow";
import { SwitchRow } from "./SwitchRow";

const DESIGNS = [
  {
    key: "classic",
    name: "Classic",
    about:
      "Everything in one flow: the day as a strip, then sites, games and apps side by side. The default.",
  },
  {
    key: "ledger",
    name: "Ledger",
    about: "Your day stays on the left, the numbers scroll on the right.",
  },
] as const;

const MOTIONS = [
  ["on", "On"],
  ["off", "Off"],
  ["system", "As in Windows"],
] as const;

/** The two designs as two cards, each with a small picture of itself. */
function DesignChoice({
  chosen,
  onChoose,
}: {
  chosen: string;
  onChoose: (key: string) => void;
}) {
  return (
    <div className="looks" role="group" aria-label="Design">
      {DESIGNS.map((d) => (
        <button
          key={d.key}
          type="button"
          className="look"
          aria-pressed={d.key === chosen}
          onClick={() => {
            onChoose(d.key);
          }}
        >
          <span className={`look-picture ${d.key}`} aria-hidden="true">
            <i />
            <span>
              <i />
              <i />
              <i />
            </span>
          </span>
          <b>{d.name}</b>
          <span className="settings-hint">{d.about}</span>
        </button>
      ))}
    </div>
  );
}

/** Settings → General → Look (DS.2.4): the design and the calm mode. */
export function LookCard() {
  const { settings, change } = useSettingsStore();
  const { error, save } = useSave();
  if (settings === null) return null;
  return (
    <section className="card settings-card" aria-label="Look">
      <h2>Look</h2>
      <DesignChoice
        chosen={settings["ui.layout"]}
        onChoose={(key) => {
          save(change({ "ui.layout": key }));
        }}
      />
      <SwitchRow
        label="Calm mode"
        hint="Leaves the numbers and hides the extras, such as short explanations. No time is lost."
        checked={settings["ui.calm"]}
        onChange={(on) => {
          save(change({ "ui.calm": on }));
        }}
      />
      <SettingRow
        label="Animations"
        hint="Bars and numbers glide to a new value. “As in Windows” follows Animation effects in the Windows settings."
      >
        <Segmented
          label="Animations"
          options={MOTIONS}
          value={
            MOTIONS.find(([m]) => m === settings["ui.motion"])?.[0] ?? "on"
          }
          onChange={(motion) => {
            save(change({ "ui.motion": motion }), () => {
              setMotion(motion);
            });
          }}
        />
      </SettingRow>
      {error && <p className="error">{error}</p>}
    </section>
  );
}
