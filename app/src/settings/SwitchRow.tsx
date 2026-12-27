import type { ReactNode } from "react";

/** A row of Settings with its label, a hint below and a switch at the right. */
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
      <span>
        <span className="settings-label">{label}</span>
        {hint !== undefined && <span className="settings-hint">{hint}</span>}
      </span>
      <input
        type="checkbox"
        className="switch"
        checked={checked}
        disabled={disabled}
        onChange={(e) => {
          onChange(e.target.checked);
        }}
      />
    </label>
  );
}
