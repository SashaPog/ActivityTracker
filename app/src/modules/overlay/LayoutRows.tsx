import type { OverlaySettings, OverlayStatus } from "../../api";
import { SettingRow } from "../../settings/SettingRow";
import { CornerPicker } from "./CornerPicker";
import { resetOf } from "./resetOf";

/** The line under "Position", by what the overlay is doing. */
function moveHint(status: OverlayStatus, separate: boolean): string {
  if (status.move_mode) {
    return "Drag the panels where you want them, then click Done on one (or press Esc).";
  }
  const byHand = !separate && status.settings.position.type === "custom";
  return byHand
    ? "Placed by hand. Pick a corner to go back to a preset."
    : "Drag the panels anywhere. Corners follow the monitor of the window in front.";
}

const LAYOUT_HINTS = {
  separate:
    "Each widget is its own panel with its own position. Widgets at the same corner stack in the order below.",
  combined:
    "The widgets that are on are stacked in one panel, in the order below, and move together.",
};

/** Settings → Overlay: one panel or one each, and where they go. */
export function LayoutRows(props: {
  status: OverlayStatus;
  save: (next: OverlaySettings) => void;
  onMove: () => void;
}) {
  const { status, save, onMove } = props;
  const s = status.settings;
  const separate = s.layout === "separate";
  const anyOn = s.widgets.order.some((id) => s.widgets.widgets[id].on);
  return (
    <>
      <SettingRow
        label="Layout"
        hint={LAYOUT_HINTS[s.layout]}
        onReset={resetOf(status, "layout", save)}
      >
        <select
          className="control"
          aria-label="Layout"
          value={s.layout}
          onChange={(e) => {
            const layout = separate ? "combined" : "separate";
            if (e.target.value === layout) save({ ...s, layout });
          }}
        >
          <option value="combined">Combined</option>
          <option value="separate">Separate</option>
        </select>
      </SettingRow>
      <SettingRow
        label="Position"
        hint={moveHint(status, separate)}
        onReset={separate ? undefined : resetOf(status, "position", save)}
      >
        {!separate && (
          <CornerPicker
            label="Corner"
            position={s.position}
            onPick={(corner) => {
              save({ ...s, position: { type: "corner", corner } });
            }}
          />
        )}
        <button
          type="button"
          className="control"
          aria-pressed={status.move_mode}
          disabled={status.move_mode || !anyOn}
          onClick={onMove}
        >
          {status.move_mode ? "Moving…" : "Move"}
        </button>
      </SettingRow>
    </>
  );
}
