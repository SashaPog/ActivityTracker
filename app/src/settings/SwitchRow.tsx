import { useId, type ReactNode } from "react";
import { useFound } from "./search";
import { ResetButton, RowText } from "./SettingRow";

/** A row of Settings with its label, a hint below and a switch at the right. */
export function SwitchRow(props: {
  label: ReactNode;
  hint?: ReactNode;
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
  /** Takes the setting back to its default; none while it is the default. */
  onReset?: () => void;
}) {
  const { label, hint, checked, onChange, disabled, onReset } = props;
  const id = useId();
  if (!useFound(label, hint)) return null;
  return (
    <div className="settings-row">
      <label htmlFor={id}>
        <RowText label={label} hint={hint} />
      </label>
      {onReset && <ResetButton name={label} onReset={onReset} />}
      <input
        id={id}
        type="checkbox"
        className="switch"
        checked={checked}
        disabled={disabled}
        onChange={(e) => {
          onChange(e.target.checked);
        }}
      />
    </div>
  );
}
