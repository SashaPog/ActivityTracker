import type { OverlaySettings, WidgetId, Widgets } from "../../api";
import { SwitchRow } from "../../settings/SwitchRow";
import { CornerPicker } from "./CornerPicker";
import { moveWidget, widgetItems } from "./overlaySettings";

const WIDGET_INFO: Record<WidgetId, { name: string; hint: string }> = {
  pill: { name: "A · Mini pill", hint: "One line: app, session time, AFK." },
  card: {
    name: "B · Card",
    hint: "Session time first, today's state bar, what is in front and its time today.",
  },
  blocks: {
    name: "C · Blocks",
    hint: "Browser / Games / Apps today, as in Compact.",
  },
};

/** One widget: its switch, its place in the order and its items. */
function WidgetRow(props: {
  id: WidgetId;
  index: number;
  s: OverlaySettings;
  saveWidgets: (widgets: Widgets) => void;
}) {
  const { id, index, s, saveWidgets } = props;
  const w = s.widgets[id];
  const info = WIDGET_INFO[id];
  const separate = s.layout === "separate";
  const last = index === s.widgets.order.length - 1;
  return (
    <div className="settings-widget">
      <div className="settings-widget-head">
        <SwitchRow
          label={info.name}
          hint={info.hint}
          checked={w.on}
          onChange={(on) => {
            saveWidgets({ ...s.widgets, [id]: { ...w, on } });
          }}
        />
        <div className="settings-order">
          <button
            type="button"
            className="control icon"
            aria-label={`Move ${info.name} up`}
            disabled={index === 0}
            onClick={() => {
              saveWidgets(moveWidget(s.widgets, id, -1));
            }}
          >
            ↑
          </button>
          <button
            type="button"
            className="control icon"
            aria-label={`Move ${info.name} down`}
            disabled={last}
            onClick={() => {
              saveWidgets(moveWidget(s.widgets, id, 1));
            }}
          >
            ↓
          </button>
        </div>
      </div>
      {w.on && (
        <div className="settings-widget-body">
          <div className="settings-items">
            {widgetItems(s.widgets, id).map((t) => (
              <label key={t.key} className="settings-chip">
                <input
                  type="checkbox"
                  checked={t.on}
                  onChange={(e) => {
                    saveWidgets(t.set(e.target.checked));
                  }}
                />
                {t.label}
              </label>
            ))}
          </div>
          {separate && (
            <div className="settings-inline">
              <CornerPicker
                label={`${info.name} corner`}
                position={w.position}
                onPick={(corner) => {
                  saveWidgets({
                    ...s.widgets,
                    [id]: { ...w, position: { type: "corner", corner } },
                  });
                }}
              />
              {w.position.type === "custom" && (
                <span className="settings-hint">Placed by hand</span>
              )}
            </div>
          )}
        </div>
      )}
    </div>
  );
}

/** Settings → Overlay → Widgets: which are on, their order and items. */
export function WidgetsCard(props: {
  s: OverlaySettings;
  save: (next: OverlaySettings) => void;
}) {
  const { s, save } = props;
  const anyOn = s.widgets.order.some((id) => s.widgets[id].on);
  return (
    <section className="card settings-card" aria-label="Widgets">
      <h2>Widgets</h2>
      {!anyOn && (
        <p className="settings-warning">
          No widget is on, so nothing is shown.
        </p>
      )}
      {s.widgets.order.map((id, index) => (
        <WidgetRow
          key={id}
          id={id}
          index={index}
          s={s}
          saveWidgets={(widgets) => {
            save({ ...s, widgets });
          }}
        />
      ))}
    </section>
  );
}
