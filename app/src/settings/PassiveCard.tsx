import type { AfkThresholds } from "../api";
import { MAX_AFK_S, MIN_AFK_S } from "./appRules";
import { clampPassiveCap, MAX_PASSIVE_CAP_H } from "./passiveCap";
import { SecondsField } from "./SecondsField";
import { SettingField } from "./SettingRows";
import { useSetting } from "./useSetting";

/** How long without input is AFK, for one kind of app. */
function ThresholdRow(props: { of: keyof AfkThresholds; hint?: string }) {
  const setting = useSetting(props.of);
  if (setting.value === null) return null;
  return (
    <SettingField setting={setting} hint={props.hint}>
      <SecondsField
        label={`${setting.name}: idle after, seconds`}
        value={setting.value}
        onSave={(s) => {
          if (s !== null) setting.set(s);
        }}
      />
      <span className="settings-unit">s</span>
    </SettingField>
  );
}

function PassiveLimitRow() {
  const setting = useSetting("afk.passive_cap_h");
  if (setting.value === null) return null;
  return (
    <SettingField
      setting={setting}
      hint="Without input for longer than this, time counts as AFK even if a video is still playing."
    >
      <input
        type="number"
        className="control"
        aria-label={`${setting.name}, hours`}
        min={1}
        max={MAX_PASSIVE_CAP_H}
        value={setting.value}
        onChange={(e) => {
          const h = clampPassiveCap(Number(e.target.value));
          if (h !== null) setting.set(h);
        }}
      />
      <span className="settings-unit">h</span>
    </SettingField>
  );
}

/** Settings → Tracking → Passive and AFK (tasks 5.4, 5.5). */
export function PassiveCard() {
  return (
    <section className="card settings-card" aria-label="Tracking">
      <h2>AFK</h2>
      <ThresholdRow
        of="afk.default_s"
        hint={`No input for this long (${String(MIN_AFK_S)}–${String(MAX_AFK_S)} s) is AFK, or passive: see Passive on the left.`}
      />
      <ThresholdRow of="afk.browser_s" />
      <ThresholdRow of="afk.game_s" />
      <PassiveLimitRow />
    </section>
  );
}
