import { pinSetDetailed, type PinStatus } from "../../api";
import { useSave } from "../../settings/pageState";
import { SwitchRow } from "../../settings/SwitchRow";
import { icons } from "../../shell/icons";

/** What the screen is asked to do about the PIN. */
export type PinStep = "set" | "remove" | "reset";

export function PinCard(props: {
  status: PinStatus;
  onStep: (step: PinStep) => void;
  onChanged: () => void;
}) {
  const { status, onStep, onChanged } = props;
  const { error, save } = useSave();
  const button = (step: PinStep, label: string) => (
    <button
      type="button"
      className="control"
      onClick={() => {
        onStep(step);
      }}
    >
      {label}
    </button>
  );
  if (!status.has_pin)
    return (
      <section className="card settings-card" aria-label="PIN">
        <h2 className="privacy-title">{icons.privacy}PIN</h2>
        <p className="settings-warning">
          No PIN is set: anyone at this PC can open these rules and see Hidden
          time.
        </p>
        <div className="settings-inline">{button("set", "Set a PIN")}</div>
      </section>
    );
  return (
    <section className="card settings-card" aria-label="PIN">
      <h2 className="privacy-title">{icons.privacy}PIN</h2>
      <div className="settings-inline">
        {button("set", "Change PIN")}
        {button("remove", "Remove PIN")}
        {button("reset", "Reset…")}
      </div>
      <SwitchRow
        label="Detailed mode needs the PIN"
        hint="Window titles and pages stay behind the PIN."
        checked={status.detailed_requires_pin}
        onChange={(on) => {
          save(pinSetDetailed(on), onChanged);
        }}
      />
      {error && <p className="error">{error}</p>}
    </section>
  );
}

export function ThreatModel() {
  return (
    <details className="card settings-card privacy-threat">
      <summary>
        {icons.shield}
        What this protects, and what not
      </summary>
      <p>
        It protects against someone browsing this dashboard on this PC while a
        PIN is set.
      </p>
      <p>
        It does <b>not</b> protect against someone with a copy of the database
        file (rules and Hidden data are readable there), against malware, or
        against an administrator using your Windows account. Backups made before
        a rule still hold what it hides now.
      </p>
      <p className="settings-note">
        Ignore and Alias never store the real name, so even a copy shows only
        the alias or “Private time”. Nothing ever leaves this PC.
      </p>
    </details>
  );
}
