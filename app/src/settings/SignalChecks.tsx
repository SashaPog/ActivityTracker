import type { AppInfo, PassiveSignals } from "../api";
import { SIGNALS } from "./appRules";

/**
 * What keeps the app passive while it is idle (SPEC §4.2). Nothing ticked:
 * it is never passive.
 */
export function SignalChecks(props: {
  app: AppInfo;
  onChange: (signals: PassiveSignals | null) => void;
}) {
  const { app, onChange } = props;
  const ticked = app.signals ?? app.default_signals;
  return (
    <fieldset className="signal-checks">
      <legend>Passive when</legend>
      {SIGNALS.map(([key, name]) => (
        <label key={key}>
          <input
            type="checkbox"
            checked={ticked[key]}
            onChange={(e) => {
              onChange({ ...ticked, [key]: e.target.checked });
            }}
          />
          {name}
        </label>
      ))}
      {app.signals && (
        <button
          type="button"
          className="show-more"
          aria-label={`Default signals of ${app.name}`}
          onClick={() => {
            onChange(null);
          }}
        >
          Default
        </button>
      )}
    </fieldset>
  );
}
