import type { CountPart, Counts } from "../../api";
import { SettingRow } from "../SettingRow";
import { LIST_NAMES, PARTS } from "./text";

/** The part's rules in plain words, and which list changes them. */
export function RulesTab(props: { part: CountPart; counts: Counts }) {
  const { part, counts } = props;
  return (
    <section className="card settings-card" aria-label="Rules">
      <h2>Rules</h2>
      {PARTS[part].rules.map(([name, text]) => (
        <SettingRow key={name} label={name} hint={text} />
      ))}
      <p className="settings-note">
        {counts.working
          ? `The ${LIST_NAMES[counts.working].toLowerCase()} is on.`
          : "No list is on: everything goes by these rules."}
      </p>
    </section>
  );
}
