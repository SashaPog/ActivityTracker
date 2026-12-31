import type { Settings } from "../api";
import { isSame } from "./changed";
import { NAMES } from "./names";
import { useSave } from "./pageState";
import { useSettingsStore } from "./SettingsStore";

/** One setting for its row: value, saving, and the way back to the default. */
export function useSetting<K extends keyof Settings>(key: K) {
  const { settings, defaults, change } = useSettingsStore();
  const { error, save } = useSave();
  const set = (value: Settings[K]) => {
    save(change({ [key]: value }));
  };
  const value = settings === null ? null : settings[key];
  const usual = defaults?.[key];
  const isDefault = usual === undefined || isSame(value, usual);
  return {
    name: NAMES[key] ?? key,
    /** `null` until loaded. */
    value,
    set,
    error,
    onReset: isDefault
      ? undefined
      : () => {
          set(usual);
        },
  };
}
