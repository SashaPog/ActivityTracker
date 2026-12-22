import { useState } from "react";
import { modulesSet, toApiError, type ModuleInfo } from "../api";
import { moduleNote } from "./moduleNote";

/**
 * Settings → Modules (task R.15.2): one switch for each part of the tracker
 * that can be turned off while the app runs. A switch works at once; time
 * that was recorded stays as it is.
 */
export function ModulesPage(props: {
  modules: ModuleInfo[];
  onChange: (modules: ModuleInfo[]) => void;
}) {
  const { modules, onChange } = props;
  const [error, setError] = useState<string | null>(null);

  const toggle = (key: string, on: boolean) => {
    setError(null);
    modulesSet(key, on).then(onChange, (e: unknown) => {
      setError(toApiError(e).message);
    });
  };

  return (
    <section className="card settings-card" aria-label="Modules">
      <h2>Modules</h2>
      <p className="settings-note">
        Switch off what you don't use. Time that was already recorded stays.
      </p>
      {modules.map((m) => (
        <label className="settings-row" key={m.key}>
          <input
            type="checkbox"
            checked={m.chosen}
            onChange={(e) => {
              toggle(m.key, e.target.checked);
            }}
          />
          <span>
            <span className="settings-label">{m.name}</span>
            <span className="settings-hint">{moduleNote(m)}</span>
          </span>
        </label>
      ))}
      {error && <p className="error">{error}</p>}
    </section>
  );
}
