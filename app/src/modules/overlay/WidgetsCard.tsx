import type { OverlaySettings, WidgetInfo, Widgets } from "../../api";
import { SwitchRow } from "../../settings/SwitchRow";
import { CornerPicker } from "./CornerPicker";
import { moveWidget, widgetItems, withWidget } from "./overlaySettings";

/** One widget: its switch, its place in the order and its items. */
function WidgetRow(props: {
  info: WidgetInfo;
  index: number;
  s: OverlaySettings;
  saveWidgets: (widgets: Widgets) => void;
}) {
  const { info, index, s, saveWidgets } = props;
  const id = info.id;
  const w = s.widgets.widgets[id];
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
            saveWidgets(withWidget(s.widgets, id, { on }));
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
            {widgetItems(s.widgets, info).map((t) => (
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
                  saveWidgets(
                    withWidget(s.widgets, id, {
                      position: { type: "corner", corner },
                    }),
                  );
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
  widgets: WidgetInfo[];
  save: (next: OverlaySettings) => void;
}) {
  const { s, save } = props;
  // Widgets whose module is off are not offered, in the table's words.
  const listed = s.widgets.order
    .map((id) => props.widgets.find((w) => w.id === id))
    .filter((info) => info?.available === true);
  const anyOn = listed.some((info) => info && s.widgets.widgets[info.id].on);
  return (
    <section className="card settings-card" aria-label="Widgets">
      <h2>Widgets</h2>
      {!anyOn && (
        <p className="settings-warning">
          No widget is on, so nothing is shown.
        </p>
      )}
      {listed.map((info, index) =>
        info ? (
          <WidgetRow
            key={info.id}
            info={info}
            index={index}
            s={s}
            saveWidgets={(widgets) => {
              save({ ...s, widgets });
            }}
          />
        ) : null,
      )}
    </section>
  );
}
