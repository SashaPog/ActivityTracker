import { useEffect, useState, type CSSProperties } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { onOverlay, overlayMoveEnd, type OverlayPayload } from "../api/overlay";
import { overlayRows } from "./view";

/**
 * The overlay window (SPEC §9.10): a few lines over whatever is in front.
 * Click-through and never focused, except in Move mode, where it can be
 * dragged and ends with Done (or Esc) or Cancel.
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
  const rows = overlayRows(p);
  return (
    <div className={`overlay-root anchor-${p.anchor}`}>
      <div
        className={moving ? "overlay-card moving" : "overlay-card"}
        style={{ "--overlay-opacity": p.opacity } as CSSProperties}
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
        {rows.length === 0 && <div className="overlay-row">Overlay</div>}
        {rows.map((r) => (
          <div key={r.key} className={`overlay-row ${r.kind}`}>
            <span className="overlay-label">{r.label}</span>
            {r.value !== null && (
              <span className="overlay-value">{r.value}</span>
            )}
          </div>
        ))}
        {moving && (
          <div className="overlay-move">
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
    </div>
  );
}
