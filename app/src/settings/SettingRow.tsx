import type { ReactNode } from "react";
import { Marked, useFound } from "./search";

/** "Reset", on a row whose setting is not the default. */
export function ResetButton(props: { name: ReactNode; onReset: () => void }) {
  const name = typeof props.name === "string" ? props.name : "this setting";
  return (
    <button
      type="button"
      className="settings-reset"
      title="Back to the default"
      aria-label={`Reset ${name}`}
      onClick={props.onReset}
    >
      Reset
    </button>
  );
}

/** The name of a row and its hint. */
export function RowText(props: { label: ReactNode; hint?: ReactNode }) {
  return (
    <>
      <span className="settings-label">
        <Marked text={props.label} />
      </span>
      {props.hint !== undefined && (
        <span className="settings-hint">
          <Marked text={props.hint} />
        </span>
      )}
    </>
  );
}

/** A row of Settings: the name and a hint, its controls at the right. */
export function SettingRow(props: {
  label: ReactNode;
  hint?: ReactNode;
  children?: ReactNode;
  /** Takes the setting back to its default; none while it is the default. */
  onReset?: () => void;
}) {
  const { label, hint, children, onReset } = props;
  if (!useFound(label, hint)) return null;
  return (
    <div className="settings-row plain">
      <span>
        <RowText label={label} hint={hint} />
      </span>
      {onReset && <ResetButton name={label} onReset={onReset} />}
      {children !== undefined && (
        <span className="settings-control">{children}</span>
      )}
    </div>
  );
}
