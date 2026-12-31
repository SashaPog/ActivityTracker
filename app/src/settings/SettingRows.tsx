import type { ReactNode } from "react";
import type { Settings } from "../api";
import { Segmented } from "../shell/Segmented";
import { SettingRow } from "./SettingRow";
import { SwitchRow } from "./SwitchRow";
import { useSetting } from "./useSetting";

/** The settings whose value is a `T`. */
type KeyOf<T> = {
  [K in keyof Settings]: Settings[K] extends T ? K : never;
}[keyof Settings];

/** The row of a setting that is on or off. */
export function SettingSwitch(props: { of: KeyOf<boolean>; hint?: string }) {
  const { name, value, set, error, onReset } = useSetting(props.of);
  if (value === null) return null;
  return (
    <>
      <SwitchRow
        label={name}
        hint={props.hint}
        checked={value}
        onChange={set}
        onReset={onReset}
      />
      {error && <p className="error">{error}</p>}
    </>
  );
}

/** The row of a setting around its control, and why a save failed. */
export function SettingField(props: {
  setting: { name: string; error: string | null; onReset?: () => void };
  hint?: string;
  children: ReactNode;
}) {
  const { name, error, onReset } = props.setting;
  return (
    <>
      <SettingRow label={name} hint={props.hint} onReset={onReset}>
        {props.children}
      </SettingRow>
      {error && <p className="error">{error}</p>}
    </>
  );
}

/** The row of a setting that is one of a few choices, side by side. */
export function SettingChoice(props: {
  of: KeyOf<string>;
  options: readonly (readonly [string, string])[];
  hint?: string;
}) {
  const setting = useSetting(props.of);
  if (setting.value === null) return null;
  return (
    <SettingField setting={setting} hint={props.hint}>
      <Segmented
        label={setting.name}
        options={props.options}
        value={setting.value}
        onChange={setting.set}
      />
    </SettingField>
  );
}
