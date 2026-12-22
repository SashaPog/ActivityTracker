import type { OverlaySettings } from "../../api";
import { clampKeep } from "./overlaySettings";

/** "Restart on switch" or "Keep for N min": when the session timer starts again. */
export function SessionRule(props: {
  s: OverlaySettings;
  save: (next: OverlaySettings) => void;
}) {
  const { s, save } = props;
  return (
    <div className="settings-field">
      <span className="settings-label">Session</span>
      <label className="settings-row">
        <input
          type="radio"
          name="session-rule"
          checked={s.session_rule === "restart"}
          onChange={() => {
            save({ ...s, session_rule: "restart" });
          }}
        />
        <span className="settings-label">Restart on switch</span>
      </label>
      <label className="settings-row">
        <input
          type="radio"
          name="session-rule"
          checked={s.session_rule === "keep"}
          onChange={() => {
            save({ ...s, session_rule: "keep" });
          }}
        />
        <span className="settings-label">
          Keep for{" "}
          <input
            type="number"
            className="control session-keep"
            min={1}
            max={30}
            value={s.session_keep_min}
            disabled={s.session_rule !== "keep"}
            onChange={(e) => {
              const n = clampKeep(Number(e.target.value));
              if (n !== null) save({ ...s, session_keep_min: n });
            }}
          />{" "}
          min
        </span>
      </label>
      <span className="settings-hint">
        Coming back to the same app within this time continues its session; a
        longer break, or Away, starts a new one. AFK never restarts it.
      </span>
    </div>
  );
}
