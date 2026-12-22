import { useEffect, useState } from "react";
import {
  autostartGet,
  autostartSet,
  settingsSet,
  toApiError,
  type Autostart,
} from "../api";
import { useSettingsStore } from "./SettingsStore";

/** "Start with Windows": the state and the switch, with the error of either. */
function useAutostart(onError: (message: string | null) => void) {
  const [autostart, setAutostart] = useState<Autostart | null>(null);
  useEffect(() => {
    let cancelled = false;
    autostartGet().then(
      (a) => {
        if (!cancelled) setAutostart(a);
      },
      (e: unknown) => {
        if (!cancelled) onError(toApiError(e).message);
      },
    );
    return () => {
      cancelled = true;
    };
  }, [onError]);

  const toggle = (on: boolean) => {
    onError(null);
    autostartSet(on).then(
      () => {
        setAutostart({ available: true, enabled: on });
      },
      (e: unknown) => {
        onError(toApiError(e).message);
      },
    );
  };
  return { autostart, toggle };
}

/**
 * Settings → General: "Start with Windows" (task 3.8) and the dashboard's
 * "Show seconds" (task 4.10.1).
 */
export function GeneralPage() {
  const { settings, setSettings, error: loadError } = useSettingsStore();
  const [error, setError] = useState<string | null>(null);
  const { autostart, toggle } = useAutostart(setError);
  const seconds = settings?.["dashboard.show_seconds"] ?? null;
  const shownError = error ?? loadError;

  const toggleSeconds = (on: boolean) => {
    setError(null);
    settingsSet({ "dashboard.show_seconds": on }).then(
      () => {
        setSettings((s) => s && { ...s, "dashboard.show_seconds": on });
      },
      (e: unknown) => {
        setError(toApiError(e).message);
      },
    );
  };

  return (
    <section className="card settings-card" aria-label="General">
      <h2>General</h2>
      {autostart?.available === false && (
        <p className="settings-note">
          Start with Windows is only available in the installed app. Dev builds
          never start with Windows.
        </p>
      )}
      {autostart?.available === true && (
        <label className="settings-row">
          <input
            type="checkbox"
            checked={autostart.enabled}
            onChange={(e) => {
              toggle(e.target.checked);
            }}
          />
          <span>
            <span className="settings-label">Start with Windows</span>
            <span className="settings-hint">
              Starts in the tray, without opening this window.
            </span>
          </span>
        </label>
      )}
      {seconds !== null && (
        <label className="settings-row">
          <input
            type="checkbox"
            checked={seconds}
            onChange={(e) => {
              toggleSeconds(e.target.checked);
            }}
          />
          <span>
            <span className="settings-label">Show seconds</span>
            <span className="settings-hint">
              Every time on the dashboard shows seconds, e.g. “14 min 15 s”. The
              overlay and the popup have their own switch.
            </span>
          </span>
        </label>
      )}
      {shownError && <p className="error">{shownError}</p>}
    </section>
  );
}
