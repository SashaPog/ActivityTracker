import { useSave } from "./pageState";
import { useSettingsStore } from "./SettingsStore";
import { SwitchRow } from "./SwitchRow";

const DESIGNS = [
  {
    key: "ledger",
    name: "Ledger",
    about:
      "Your day stays on the left, the numbers scroll on the right. The default.",
  },
  {
    key: "classic",
    name: "Classic",
    about:
      "Everything in one flow: the day as a strip, then sites, games and apps side by side.",
  },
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
      <GuideRow />
      {error && <p className="error">{error}</p>}
    </section>
  );
}
