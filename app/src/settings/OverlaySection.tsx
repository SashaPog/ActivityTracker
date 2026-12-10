import { useCallback, useEffect, useState } from "react";
import {
  onOverlayChanged,
  overlayGet,
  overlayMoveStart,
  overlaySet,
  toApiError,
  type Corner,
  type OverlayItems,
  type OverlaySettings,
  type OverlayStatus,
} from "../api";
import { hotkeyFromEvent } from "../overlay/view";

const CORNERS: { corner: Corner; label: string }[] = [
  { corner: "top_left", label: "Top left" },
  { corner: "top_right", label: "Top right" },
  { corner: "bottom_left", label: "Bottom left" },
  { corner: "bottom_right", label: "Bottom right" },
];

const ITEMS: { key: keyof OverlayItems; label: string; hint?: string }[] = [
  { key: "app", label: "App in front", hint: "and the time on it" },
  { key: "used", label: "Used today" },
  { key: "active", label: "Active today" },
  { key: "afk", label: "AFK today" },
  {
    key: "game",
    label: "Game in front",
    hint: "its played and AFK time today",
  },
];

/** The Overlay section of Settings (SPEC §9.7, §9.10). */
export function OverlaySection() {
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

  const move = () => {
    setError(null);
    overlayMoveStart().then(setStatus, (e: unknown) => {
      setError(toApiError(e).message);
    });
  };

  const corner = s.position.type === "corner" ? s.position.corner : null;

  return (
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
            A small always-on-top panel over any window. Clicks go through it
            and it never takes focus. Works over windowed and borderless games;
            exclusive fullscreen is not supported, so switch those games to
            borderless.
          </span>
        </span>
      </label>

      {s.enabled && (
        <>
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

          <div className="settings-field">
            <span className="settings-label">Position</span>
            <div className="settings-inline">
              <div className="segmented" role="group" aria-label="Corner">
                {CORNERS.map((c) => (
                  <button
                    key={c.corner}
                    type="button"
                    aria-pressed={corner === c.corner}
                    onClick={() => {
                      save({
                        ...s,
                        position: { type: "corner", corner: c.corner },
                      });
                    }}
                  >
                    {c.label}
                  </button>
                ))}
              </div>
              <button
                type="button"
                className="control"
                aria-pressed={status.move_mode}
                disabled={status.move_mode}
                onClick={move}
              >
                {status.move_mode ? "Moving…" : "Move"}
              </button>
            </div>
            <span className="settings-hint">
              {status.move_mode
                ? "Drag the overlay where you want it, then click Done on it (or press Esc)."
                : s.position.type === "custom"
                  ? "Placed by hand. Pick a corner to go back to a preset."
                  : "Corners follow the monitor of the window in front."}
            </span>
          </div>

          <div className="settings-field">
            <span className="settings-label">Show</span>
            {ITEMS.map((it) => (
              <label key={it.key} className="settings-row">
                <input
                  type="checkbox"
                  checked={s.items[it.key]}
                  onChange={(e) => {
                    save({
                      ...s,
                      items: { ...s.items, [it.key]: e.target.checked },
                    });
                  }}
                />
                <span className="settings-label">
                  {it.label}
                  {it.hint && (
                    <span className="settings-hint inline"> · {it.hint}</span>
                  )}
                </span>
              </label>
            ))}
          </div>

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
          </label>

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
        </>
      )}
      {error && <p className="error">{error}</p>}
    </section>
  );
}
