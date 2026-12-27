import type { AfkThresholds, Settings } from "../api";
import { MAX_AFK_S, MIN_AFK_S } from "./appRules";
import { useSave } from "./pageState";
import { clampPassiveCap, MAX_PASSIVE_CAP_H } from "./passiveCap";
import { SecondsField } from "./SecondsField";
import { SettingRow } from "./SettingRow";
import { useSettingsStore } from "./SettingsStore";

const THRESHOLDS: {
  key: keyof AfkThresholds;
  label: string;
  hint?: string;
}[] = [
  {
    key: "afk.default_s",
    label: "Apps",
    hint: `No input for this long (${String(MIN_AFK_S)}–${String(MAX_AFK_S)} s) is AFK, or passive: see Passive on the left.`,
  },
  { key: "afk.browser_s", label: "Browsers" },
  { key: "afk.game_s", label: "Games" },
];

/** Settings → Tracking → Passive and AFK (tasks 5.4, 5.5). */
export function PassiveCard() {
  const { settings, change, error: loadError } = useSettingsStore();
  const { error, save } = useSave();
  const saveChanges = (changes: Partial<Settings>) => {
    save(change(changes));
  };

  return (
    <section className="card settings-card" aria-label="Tracking">
      <h2>AFK</h2>
      {settings !== null &&
        THRESHOLDS.map(({ key, label, hint }) => (
          <SettingRow key={key} label={label} hint={hint}>
            <SecondsField
              label={`${label}: idle after, seconds`}
              value={settings[key]}
              onSave={(s) => {
                if (s !== null) saveChanges({ [key]: s });
              }}
            />
            <span className="settings-unit">s</span>
          </SettingRow>
        ))}
      {settings !== null && (
        <SettingRow
          label="Passive limit"
          hint="Without input for longer than this, time counts as AFK even if a video is still playing."
        >
          <input
            type="number"
            className="control"
            aria-label="Passive limit, hours"
            min={1}
            max={MAX_PASSIVE_CAP_H}
            value={settings["afk.passive_cap_h"]}
            onChange={(e) => {
              const h = clampPassiveCap(Number(e.target.value));
              if (h !== null) saveChanges({ "afk.passive_cap_h": h });
            }}
          />
          <span className="settings-unit">h</span>
        </SettingRow>
      )}
      {(error ?? loadError) && <p className="error">{error ?? loadError}</p>}
    </section>
  );
}
