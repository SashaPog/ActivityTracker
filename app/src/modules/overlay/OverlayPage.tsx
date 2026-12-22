import { useCallback, useEffect, useState } from "react";
import {
  onOverlayChanged,
  overlayGet,
  overlayMoveStart,
  overlaySet,
  toApiError,
  type Corner,
  type OverlayPosition,
  type OverlaySettings,
  type OverlayStatus,
  type WidgetId,
  type Widgets,
} from "../../api";
import { hotkeyFromEvent } from "../../overlay/view";
import {
  moveWidget,
  widgetItems,
  type ItemToggle,
  clampKeep,
} from "./overlaySettings";

const CORNERS: { corner: Corner; label: string }[] = [
  { corner: "top_left", label: "Top left" },
  { corner: "top_right", label: "Top right" },
  { corner: "bottom_left", label: "Bottom left" },
  { corner: "bottom_right", label: "Bottom right" },
];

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

function CornerPicker({
  position,
  onPick,
  label,
}: {
  position: OverlayPosition;
  onPick: (c: Corner) => void;
  label: string;
}) {
  const current = position.type === "corner" ? position.corner : null;
  return (
    <div className="segmented" role="group" aria-label={label}>
      {CORNERS.map((c) => (
        <button
          key={c.corner}
          type="button"
          aria-pressed={current === c.corner}
          onClick={() => {
            onPick(c.corner);
          }}
        >
          {c.label}
        </button>
      ))}
    </div>
  );
}

/** Settings → Overlay (SPEC §9.7, §9.10). */
export function OverlayPage() {
  const [status, setStatus] = useState<OverlayStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [capturing, setCapturing] = useState(false);

  const load = useCallback(() => {
    overlayGet().then(setStatus, (e: unknown) => {
      setError(toApiError(e).message);
    });
  }, []);

  useEffect(() => {
    load();
    const off = onOverlayChanged(load);
    return () => {
      void off.then((f) => {
        f();
      });
    };
  }, [load]);

  if (!status) {
    return error ? <p className="error">{error}</p> : null;
  }
  const s = status.settings;

  const save = (next: OverlaySettings) => {
    setError(null);
    overlaySet(next).then(setStatus, (e: unknown) => {
      setError(toApiError(e).message);
    });
  };
  const saveWidgets = (widgets: Widgets) => {
    save({ ...s, widgets });
  };
  const move = () => {
    setError(null);
    overlayMoveStart().then(setStatus, (e: unknown) => {
      setError(toApiError(e).message);
    });
  };

  const separate = s.layout === "separate";
  const anyOn = s.widgets.order.some((id) => s.widgets[id].on);

  return (
    <>
      <section className="card settings-card" aria-label="Overlay">
        <h2>Overlay</h2>
        <label className="settings-row">
          <input
            type="checkbox"
            checked={s.enabled}
            onChange={(e) => {
              save({ ...s, enabled: e.target.checked });
            }}
          />
          <span>
            <span className="settings-label">Show the overlay</span>
            <span className="settings-hint">
              Small always-on-top panels over any window. Clicks go through them
              and they never take focus. Works over windowed and borderless
              games; exclusive fullscreen is not supported, so switch those
              games to borderless. Off: no hotkey is registered.
            </span>
          </span>
        </label>
        {error && <p className="error">{error}</p>}
      </section>

      {s.enabled && (
        <>
          <section className="card settings-card" aria-label="Showing">
            <h2>Showing</h2>
            <label className="settings-row">
              <input
                type="checkbox"
                checked={s.visible}
                onChange={(e) => {
                  save({ ...s, visible: e.target.checked });
                }}
              />
              <span>
                <span className="settings-label">Shown now</span>
                <span className="settings-hint">
                  The hotkey toggles this too.
                </span>
              </span>
            </label>

            <div className="settings-field">
              <span className="settings-label">Hotkey</span>
              <div className="settings-inline">
                <button
                  type="button"
                  className="control hotkey"
                  aria-pressed={capturing}
                  onClick={() => {
                    setCapturing(!capturing);
                  }}
                  onKeyDown={(e) => {
                    if (!capturing) return;
                    e.preventDefault();
                    if (e.key === "Escape") {
                      setCapturing(false);
                      return;
                    }
                    const hk = hotkeyFromEvent(e);
                    if (hk) {
                      setCapturing(false);
                      save({ ...s, hotkey: hk });
                    }
                  }}
                  onBlur={() => {
                    setCapturing(false);
                  }}
                >
                  {capturing ? "Press a shortcut…" : s.hotkey}
                </button>
                <span className="settings-hint">
                  {capturing
                    ? "Ctrl, Alt or Win plus a letter, digit or F-key. Esc cancels."
                    : "Click to change."}
                </span>
              </div>
              {status.hotkey_error && (
                <p className="settings-warning" role="alert">
                  {status.hotkey_error}
                </p>
              )}
            </div>

            <label className="settings-row">
              <input
                type="checkbox"
                checked={s.auto_hide === "games"}
                onChange={(e) => {
                  save({ ...s, auto_hide: e.target.checked ? "games" : "off" });
                }}
              />
              <span>
                <span className="settings-label">Only show over games</span>
                <span className="settings-hint">
                  Hides the overlay while a non-game app is in front.
                </span>
              </span>
            </label>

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
                Coming back to the same app within this time continues its
                session; a longer break, or Away, starts a new one. AFK never
                restarts it.
              </span>
            </div>

            <label className="settings-row">
              <input
                type="checkbox"
                checked={s.show_seconds}
                onChange={(e) => {
                  save({ ...s, show_seconds: e.target.checked });
                }}
              />
              <span>
                <span className="settings-label">Show seconds</span>
                <span className="settings-hint">
                  Times tick every second (&quot;8 min 12 s&quot;). Off: whole
                  minutes.
                </span>
              </span>
            </label>

            <label className="settings-field">
              <span className="settings-label">Opacity {s.opacity}%</span>
              <input
                type="range"
                min={30}
                max={100}
                step={5}
                value={s.opacity}
                onChange={(e) => {
                  save({ ...s, opacity: Number(e.target.value) });
                }}
              />
              <span className="settings-hint">
                Fades the panels, never the text.
              </span>
            </label>
          </section>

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
              {separate
                ? "Each widget is its own panel with its own position. Widgets at the same corner stack in the order below."
                : "The widgets that are on are stacked in one panel, in the order below, and move together."}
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
                onClick={move}
              >
                {status.move_mode ? "Moving…" : "Move"}
              </button>
              <span className="settings-hint">
                {status.move_mode
                  ? "Drag the panels where you want them, then click Done on one (or press Esc)."
                  : !separate && s.position.type === "custom"
                    ? "Placed by hand. Pick a corner to go back to a preset."
                    : "Drag the panels anywhere. Corners follow the monitor of the window in front."}
              </span>
            </div>
          </section>

          <section className="card settings-card" aria-label="Widgets">
            <h2>Widgets</h2>
            {!anyOn && (
              <p className="settings-warning">
                No widget is on, so nothing is shown.
              </p>
            )}
            {s.widgets.order.map((id, n) => {
              const w = s.widgets[id];
              const info = WIDGET_INFO[id];
              const toggles: ItemToggle[] = widgetItems(s.widgets, id);
              return (
                <div key={id} className="settings-widget">
                  <div className="settings-widget-head">
                    <label className="settings-row">
                      <input
                        type="checkbox"
                        checked={w.on}
                        onChange={(e) => {
                          saveWidgets({
                            ...s.widgets,
                            [id]: { ...w, on: e.target.checked },
                          });
                        }}
                      />
                      <span>
                        <span className="settings-label">{info.name}</span>
                        <span className="settings-hint">{info.hint}</span>
                      </span>
                    </label>
                    <div className="settings-order">
                      <button
                        type="button"
                        className="control icon"
                        aria-label={`Move ${info.name} up`}
                        disabled={n === 0}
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
                        disabled={n === s.widgets.order.length - 1}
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
                        {toggles.map((t) => (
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
                                [id]: {
                                  ...w,
                                  position: { type: "corner", corner },
                                },
                              });
                            }}
                          />
                          {w.position.type === "custom" && (
                            <span className="settings-hint">
                              Placed by hand
                            </span>
                          )}
                        </div>
                      )}
                    </div>
                  )}
                </div>
              );
            })}
          </section>
        </>
      )}
    </>
  );
}
