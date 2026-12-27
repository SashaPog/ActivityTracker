import { modulesSet } from "../api";
import { useModules } from "../shell/ModulesContext";
import { moduleHint } from "./moduleNote";
import { useSave } from "./pageState";
import { SettingRow } from "./SettingRow";
import { SwitchRow } from "./SwitchRow";

/**
 * Settings → Modules (task R.15.2): one switch for each part of the tracker
 * that can be turned off while the app runs. A switch works at once; time
 * that was recorded stays as it is.
 */
export function ModulesPage() {
  const { modules, setModules } = useModules();
  const { error, save } = useSave();

  return (
    <section className="card settings-card" aria-label="Modules">
      <h2>Modules</h2>
      <p className="settings-note">
        Switch off what you don&apos;t use. Time that was already recorded
        stays.
      </p>
      {modules.map((m) => (
        <SwitchRow
          key={m.key}
          label={m.name}
          hint={moduleHint(m)}
          checked={m.chosen}
          onChange={(on) => {
            save(modulesSet(m.key, on), setModules);
          }}
        />
      ))}
      <SettingRow label="Privacy" hint="Part of the core.">
        <span className="settings-badge">always on</span>
      </SettingRow>
      {error && <p className="error">{error}</p>}
    </section>
  );
}
