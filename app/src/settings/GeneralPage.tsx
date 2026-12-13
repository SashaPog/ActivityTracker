import { useEffect, useState } from "react";
import {
  autostartGet,
  autostartSet,
  settingsGet,
  settingsSet,
  toApiError,
  type Autostart,
} from "../api";

/**
 * Settings → General: "Start with Windows" (task 3.8) and the dashboard's
 * "Show seconds" (task 4.10.1).
 */
export function GeneralPage() {
  const [autostart, setAutostart] = useState<Autostart | null>(null);
  const [seconds, setSeconds] = useState<boolean | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    settingsGet().then(
      (s) => {
        if (!cancelled) setSeconds(s["dashboard.show_seconds"]);
      },
      (e: unknown) => {
        if (!cancelled) setError(toApiError(e).message);
      },
    );
    autostartGet().then(
      (a) => {
        if (!cancelled) setAutostart(a);
      },
      (e: unknown) => {
        if (!cancelled) setError(toApiError(e).message);
      },
    );
    return () => {
      cancelled = true;
    };
  }, []);

  const toggle = (on: boolean) => {
    setError(null);
    autostartSet(on).then(
      () => {
        setAutostart({ available: true, enabled: on });
      },
      (e: unknown) => {
        setError(toApiError(e).message);
      },
    );
  };

  const toggleSeconds = (on: boolean) => {
    setError(null);
    settingsSet({ "dashboard.show_seconds": on }).then(
      () => {
        setSeconds(on);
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
      {error && <p className="error">{error}</p>}
    </section>
  );
}
