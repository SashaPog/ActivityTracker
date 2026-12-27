import type { OverlaySettings } from "../../api";
import { SettingRow } from "../../settings/SettingRow";
import { clampKeep } from "./overlaySettings";

/** Settings → Overlay → Session: when the session timer starts again. */
export function SessionRule(props: {
  s: OverlaySettings;
  save: (next: OverlaySettings) => void;
}) {
  const { s, save } = props;
  return (
    <section className="card settings-card" aria-label="Session">
      <h2>Session</h2>
      <SettingRow
        label="When does a session restart?"
        hint="AFK never restarts it; Away always does."
      >
        <select
          className="control"
          aria-label="When does a session restart?"
          value={s.session_rule}
          onChange={(e) => {
            const rule = e.target.value === "keep" ? "keep" : "restart";
            save({ ...s, session_rule: rule });
          }}
        >
          <option value="keep">Keep it through short breaks</option>
          <option value="restart">On every switch</option>
        </select>
      </SettingRow>
      {s.session_rule === "keep" && (
        <SettingRow
          label="Break that keeps the session"
          hint="Coming back to the same app within this time continues its session."
        >
          <input
            type="number"
            className="control"
            aria-label="Break that keeps the session, minutes"
            min={1}
            max={30}
            value={s.session_keep_min}
            onChange={(e) => {
              const n = clampKeep(Number(e.target.value));
              if (n !== null) save({ ...s, session_keep_min: n });
            }}
          />
          <span className="settings-unit">min</span>
        </SettingRow>
      )}
    </section>
  );
}
