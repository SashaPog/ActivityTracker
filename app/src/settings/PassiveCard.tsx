import { useState } from "react";
import {
  settingsSet,
  toApiError,
  type AfkThresholds,
  type Settings,
} from "../api";
import { MAX_AFK_S, MIN_AFK_S } from "./appRules";
import { clampPassiveCap, MAX_PASSIVE_CAP_H } from "./passiveCap";
import { SecondsField } from "./SecondsField";
import { useSettingsStore } from "./SettingsStore";

const THRESHOLDS: { key: keyof AfkThresholds; label: string }[] = [
  { key: "afk.default_s", label: "Apps" },
  { key: "afk.browser_s", label: "Browsers" },
  { key: "afk.game_s", label: "Games" },
];

/** Settings → Tracking → Passive and AFK (tasks 5.4, 5.5). */
export function PassiveCard() {
  const { settings, setSettings, error: loadError } = useSettingsStore();
  const [error, setError] = useState<string | null>(null);

  const save = (changes: Partial<Settings>) => {
    setError(null);
    settingsSet(changes).then(
      () => {
        setSettings((s) => s && { ...s, ...changes });
      },
      (e: unknown) => {
        setError(toApiError(e).message);
      },
    );
  };

  return (
    <section className="card settings-card" aria-label="Tracking">
      <h2>Passive and AFK</h2>
      <p className="settings-note">
        Without input, time counts as Passive while a video plays in a visible
        browser tab, the app in front plays sound or is fullscreen, or the
        microphone is in use. In games only a video or the microphone counts.
        Otherwise it is AFK.
      </p>
      {settings !== null && (
        <div className="settings-field">
          <span className="settings-label">Idle after, in seconds</span>
          <div className="settings-inline">
            {THRESHOLDS.map(({ key, label }) => (
              <span key={key} className="settings-chip">
                {label}
                <SecondsField
                  label={`${label}: idle after, seconds`}
                  value={settings[key]}
                  onSave={(s) => {
                    if (s !== null) save({ [key]: s });
                  }}
                />
              </span>
            ))}
          </div>
          <span className="settings-hint">
            Without input for this long ({MIN_AFK_S}–{MAX_AFK_S} s), the time
            since the last input becomes Passive or AFK.
          </span>
        </div>
      )}
      {settings !== null && (
        <label className="settings-field">
          <span className="settings-label">
            Passive limit{" "}
            <input
              type="number"
              className="control session-keep"
              min={1}
              max={MAX_PASSIVE_CAP_H}
              value={settings["afk.passive_cap_h"]}
              onChange={(e) => {
                const h = clampPassiveCap(Number(e.target.value));
                if (h !== null) save({ "afk.passive_cap_h": h });
              }}
            />{" "}
            h
          </span>
          <span className="settings-hint">
            Without input for longer than this, time counts as AFK even if a
            video is still playing.
          </span>
        </label>
      )}
      {(error ?? loadError) && <p className="error">{error ?? loadError}</p>}
    </section>
  );
}
