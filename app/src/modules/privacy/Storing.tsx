import type { RuleInput } from "../../api";
import { SwitchRow } from "../../settings/SwitchRow";
import type { Keeps } from "./rules";

/** What a new rule does with names: of the past, and in the database. */
export function Storing(props: {
  rule: RuleInput & Keeps;
  isNew: boolean;
  applyPast: boolean;
  onApplyPast: (on: boolean) => void;
  onChange: (changes: Keeps) => void;
}) {
  const { rule, isNew, applyPast, onApplyPast, onChange } = props;
  if (!isNew || rule.level === "hidden") return null;
  const alias = rule.level === "alias";
  const keeps = alias && rule.keep_name === true;
  return (
    <>
      <SwitchRow
        label="Also apply to past data"
        hint={
          keeps
            ? "Hides what is already recorded too. Deleting the rule shows it again."
            : "Rewrites what is already recorded. It cannot be undone."
        }
        checked={applyPast}
        onChange={onApplyPast}
      />
      {alias && (
        <SwitchRow
          label="Keep the real name in the database"
          hint="It is never shown while the rule stands, not even after the PIN."
          checked={keeps}
          onChange={(on) => {
            onChange({ keep_name: on });
          }}
        />
      )}
      {alias && !keeps && (
        <p className="error" role="status">
          If you delete this rule, the real names cannot be brought back.
        </p>
      )}
    </>
  );
}
