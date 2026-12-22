import {
  createContext,
  useCallback,
  useContext,
  useMemo,
  type ReactNode,
} from "react";
import { settingsGet, settingsSet, type Settings } from "../api";
import { usePage } from "./pageState";

interface Store {
  /** `null` until loaded. */
  settings: Settings | null;
  /** Saves `changes`; the settings the cards see follow once it is stored. */
  change: (changes: Partial<Settings>) => Promise<void>;
  /** Why the settings did not load. */
  error: string | null;
}

const SettingsContext = createContext<Store>({
  settings: null,
  change: () => Promise.resolve(),
  error: null,
});

/**
 * The settings, loaded once for the Settings screen: the cards of a page
 * share them, so a changed threshold reaches the others at once.
 */
export function SettingsProvider({ children }: { children: ReactNode }) {
  const { value, setValue, error } = usePage(settingsGet);
  const change = useCallback(
    (changes: Partial<Settings>) =>
      settingsSet(changes).then(() => {
        setValue((s) => s && { ...s, ...changes });
      }),
    [setValue],
  );
  const store = useMemo(
    () => ({ settings: value, change, error }),
    [value, change, error],
  );
  return <SettingsContext value={store}>{children}</SettingsContext>;
}

export function useSettingsStore(): Store {
  return useContext(SettingsContext);
}
