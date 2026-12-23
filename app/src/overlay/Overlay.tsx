import { useEffect, useState, type CSSProperties } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { onOverlay, overlayMoveEnd, type OverlayPayload } from "../api";
import { Seconds } from "./parts";
import { WIDGET_VIEWS } from "./widgets";

/** The numbers Rust sends with the content become CSS variables: the
 * opacity and the panel widths (the window is as wide as the widest). */
function rootStyle(p: OverlayPayload): CSSProperties {
  return {
    "--overlay-opacity": p.opacity,
    "--overlay-panel-min": `${String(p.panel_min)}px`,
    "--overlay-panel-max": `${String(p.panel_max)}px`,
  } as CSSProperties;
}

/**
 * An overlay window (SPEC §9.10): its widgets' panels, stacked toward its
 * corner. Click-through and never focused, except in Move mode, where it
 * can be dragged and ends with Done (or Esc) or Cancel.
 */
export function Overlay() {
  const [p, setP] = useState<OverlayPayload | null>(null);

  useEffect(() => {
    const off = onOverlay(setP);
    return () => {
      void off.then((f) => {
        f();
      });
    };
  }, []);

  const moving = p?.move_mode ?? false;
  useEffect(() => {
    if (!moving) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") void overlayMoveEnd(true);
    };
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
    };
  }, [moving]);

  if (!p) return null;
  const cls = [
    "ov-root",
    p.align_right ? "right" : "left",
    p.align_bottom ? "bottom" : "top",
    moving ? "moving" : "",
  ].join(" ");
  return (
    <div
      className={cls}
      style={rootStyle(p)}
      onMouseDown={(e) => {
        if (
          moving &&
          e.button === 0 &&
          !(e.target instanceof HTMLButtonElement)
        ) {
          void getCurrentWindow().startDragging();
        }
      }}
    >
      <Seconds.Provider value={p.show_seconds}>
        <div className="ov-stack">
          {p.widgets.map((w) => {
            const View = WIDGET_VIEWS[w.id];
            return View ? <View key={w.id} w={w} /> : null;
          })}
        </div>
      </Seconds.Provider>
      {moving && (
        <div className="ov-move">
          <span>Drag to move</span>
          <button type="button" onClick={() => void overlayMoveEnd(false)}>
            Cancel
          </button>
          <button
            type="button"
            className="primary"
            onClick={() => void overlayMoveEnd(true)}
          >
            Done
          </button>
        </div>
      )}
    </div>
  );
}
