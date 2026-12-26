import { useSave } from "./pageState";
import { useSettingsStore } from "./SettingsStore";
import { SwitchRow } from "./SwitchRow";

/** Whether input that a program made counts as the user's (SPEC §2.2.1). */
export function InputCard() {
  const { settings, change } = useSettingsStore();
  const { error, save } = useSave();
  if (settings === null) return null;
  return (
    <section className="card settings-card" aria-label="Input from programs">
      <h2>Input from programs</h2>
      <SwitchRow
        label="Trust synthetic input"
        hint="Count keys and mouse moves made by programs, such as remote desktop tools and the on-screen keyboard. Some games make input too, to avoid being AFK: with this on, that time counts as active."
        checked={settings["afk.trust_synthetic"]}
        onChange={(on) => {
          save(change({ "afk.trust_synthetic": on }));
        }}
      />
      {error && <p className="error">{error}</p>}
    </section>
  );
}
