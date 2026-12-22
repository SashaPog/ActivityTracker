import type { ReactNode } from "react";

/** A row of Settings with a checkbox, its label and a hint below. */
export function SwitchRow(props: {
  label: ReactNode;
  hint?: ReactNode;
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
}) {
  const { label, hint, checked, onChange, disabled } = props;
  return (
    <label className="settings-row">
      <input
        type="checkbox"
        checked={checked}
        disabled={disabled}
        onChange={(e) => {
          onChange(e.target.checked);
        }}
      />
      <span>
        <span className="settings-label">{label}</span>
        {hint !== undefined && <span className="settings-hint">{hint}</span>}
      </span>
    </label>
  );
}
