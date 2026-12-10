import { useEffect, useState } from "react";
import { autostartGet, autostartSet, toApiError, type Autostart } from "../api";
import { OverlaySection } from "./OverlaySection";

/**
 * The Settings screen (SPEC §9.7): "Start with Windows" (task 3.8) and the
 * overlay (task 3.11); the rest arrives with P.3.
 */
export function SettingsScreen() {
  const [autostart, setAutostart] = useState<Autostart | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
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

  return (
    <>
      <header className="topbar">
        <div className="topbar-title">
          <h1>Settings</h1>
        </div>
      </header>
      <section className="card settings-card" aria-label="General">
        <h2>General</h2>
        {autostart?.available === false && (
          <p className="settings-note">
            Start with Windows is only available in the installed app. Dev
            builds never start with Windows.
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
        {error && <p className="error">{error}</p>}
      </section>
      <OverlaySection />
    </>
  );
}
