import type { OverlaySettings, OverlayStatus } from "../../api";
import { CornerPicker } from "./CornerPicker";

/** The line under the Move button, by what the overlay is doing. */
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

/** Settings → Overlay → Layout: one panel or one each, and where they go. */
export function LayoutCard(props: {
  status: OverlayStatus;
  save: (next: OverlaySettings) => void;
  onMove: () => void;
}) {
  const { status, save, onMove } = props;
  const s = status.settings;
  const separate = s.layout === "separate";
  const anyOn = s.widgets.order.some((id) => s.widgets.widgets[id].on);
  return (
    <section className="card settings-card" aria-label="Layout">
      <h2>Layout</h2>
      <div className="segmented fit" role="group" aria-label="Layout">
        <button
          type="button"
          aria-pressed={!separate}
          onClick={() => {
            save({ ...s, layout: "combined" });
          }}
        >
          Combined
        </button>
        <button
          type="button"
          aria-pressed={separate}
          onClick={() => {
            save({ ...s, layout: "separate" });
          }}
        >
          Separate
        </button>
      </div>
      <span className="settings-hint">
        {separate ? LAYOUT_HINTS.separate : LAYOUT_HINTS.combined}
      </span>
      {!separate && (
        <div className="settings-inline">
          <CornerPicker
            label="Corner"
            position={s.position}
            onPick={(corner) => {
              save({ ...s, position: { type: "corner", corner } });
            }}
          />
        </div>
      )}
      <div className="settings-inline">
        <button
          type="button"
          className="control"
          aria-pressed={status.move_mode}
          disabled={status.move_mode || !anyOn}
          onClick={onMove}
        >
          {status.move_mode ? "Moving…" : "Move"}
        </button>
        <span className="settings-hint">{moveHint(status, separate)}</span>
      </div>
    </section>
  );
}
