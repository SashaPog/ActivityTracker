import { SettingChoice, SettingSwitch } from "./SettingRows";
import { useSetting } from "./useSetting";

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

const THEMES = [
  ["dark", "Dark"],
  ["light", "Light"],
  ["system", "As in Windows"],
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
  const { value, set, error } = useSetting("ui.layout");
  if (value === null) return null;
  return (
    <section className="card settings-card" aria-label="Look">
      <h2>Look</h2>
      <DesignChoice chosen={value} onChoose={set} />
      {error && <p className="error">{error}</p>}
      <SettingChoice
        of="ui.theme"
        options={THEMES}
        hint="“As in Windows” changes together with the mode for apps in the Windows settings. The overlay is always dark."
      />
      <SettingSwitch
        of="ui.calm"
        hint="Leaves the numbers and hides the extras, such as short explanations. No time is lost."
      />
      <SettingChoice
        of="ui.motion"
        options={MOTIONS}
        hint="Bars and numbers glide to a new value. “As in Windows” follows Animation effects in the Windows settings."
      />
    </section>
  );
}
