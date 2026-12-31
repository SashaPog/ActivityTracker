import { SettingSwitch } from "./SettingRows";

/** Whether input that a program made counts as the user's (SPEC §2.2.1). */
export function InputCard() {
  return (
    <section className="card settings-card" aria-label="Input from programs">
      <h2>Input from programs</h2>
      <SettingSwitch
        of="afk.trust_synthetic"
        hint="Count keys and mouse moves made by programs, such as remote desktop tools and the on-screen keyboard. Some games make input too, to avoid being AFK: with this on, that time counts as active."
      />
    </section>
  );
}
