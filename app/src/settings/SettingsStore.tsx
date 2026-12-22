import {
  createContext,
  useContext,
  useEffect,
  useMemo,
  useState,
  type Dispatch,
  type ReactNode,
  type SetStateAction,
} from "react";
import { settingsGet, toApiError, type Settings } from "../api";

interface Store {
  /** `null` until loaded. */
  settings: Settings | null;
  setSettings: Dispatch<SetStateAction<Settings | null>>;
  /** Why the settings did not load. */
  error: string | null;
}

const SettingsContext = createContext<Store>({
  settings: null,
  setSettings: () => undefined,
  error: null,
});

/**
 * The settings, loaded once for the Settings screen: the cards of a page
 * share them, so a changed threshold reaches the others at once.
 */
export function SettingsProvider({ children }: { children: ReactNode }) {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let cancelled = false;
    settingsGet().then(
      (s) => {
        if (!cancelled) setSettings(s);
      },
      (e: unknown) => {
        if (!cancelled) setError(toApiError(e).message);
      },
    );
    return () => {
      cancelled = true;
    };
  }, []);
  const value = useMemo(
    () => ({ settings, setSettings, error }),
    [settings, error],
  );
  return <SettingsContext value={value}>{children}</SettingsContext>;
}

export function useSettingsStore(): Store {
  return useContext(SettingsContext);
}
