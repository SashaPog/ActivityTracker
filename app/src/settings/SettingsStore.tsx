import {
  createContext,
  useCallback,
  useContext,
  useMemo,
  type ReactNode,
} from "react";
import {
  settingsDefaults,
  settingsGet,
  settingsSet,
  type Settings,
} from "../api";
import { setTimeFormat } from "../clock";
import { setMotion } from "../shell/motion";
import { setTheme } from "../shell/theme";
import { usePage } from "./pageState";

interface Store {
  /** `null` until loaded. */
  settings: Settings | null;
  /** What "Reset" goes back to; `null` until loaded, and then none is offered. */
  defaults: Settings | null;
  /** Saves `changes`; the settings the cards see follow once it is stored. */
  change: (changes: Partial<Settings>) => Promise<void>;
  /** Why the settings did not load. */
  error: string | null;
}

const SettingsContext = createContext<Store>({
  settings: null,
  defaults: null,
  change: () => Promise.resolve(),
  error: null,
});

/** What works on the whole window at once, not when a page opens. */
async function apply(changes: Partial<Settings>) {
  const motion = changes["ui.motion"];
  if (motion !== undefined) setMotion(motion);
  const theme = changes["ui.theme"];
  if (theme !== undefined) setTheme(theme);
  const time = changes["ui.time_format"];
  if (time !== undefined) await setTimeFormat(time);
}

/**
 * The settings, loaded once for the Settings screen: the cards of a page
 * share them, so a changed threshold reaches the others at once.
 */
export function SettingsProvider({ children }: { children: ReactNode }) {
  const { value, setValue, error } = usePage(settingsGet);
  const defaults = usePage(settingsDefaults).value;
  const change = useCallback(
    (changes: Partial<Settings>) =>
      settingsSet(changes)
        .then(() => apply(changes))
        .then(() => {
          setValue((s) => s && { ...s, ...changes });
        }),
    [setValue],
  );
  const store = useMemo(
    () => ({ settings: value, defaults, change, error }),
    [value, defaults, change, error],
  );
  return <SettingsContext value={store}>{children}</SettingsContext>;
}

export function useSettingsStore(): Store {
  return useContext(SettingsContext);
}
