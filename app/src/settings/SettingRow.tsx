import type { ReactNode } from "react";

/** A row of Settings: the name and a hint, its controls at the right. */
export function SettingRow(props: {
  label: ReactNode;
  hint?: ReactNode;
  children?: ReactNode;
}) {
  const { label, hint, children } = props;
  return (
    <div className="settings-row plain">
      <span>
        <span className="settings-label">{label}</span>
        {hint !== undefined && <span className="settings-hint">{hint}</span>}
      </span>
      {children !== undefined && (
        <span className="settings-control">{children}</span>
      )}
    </div>
  );
}
