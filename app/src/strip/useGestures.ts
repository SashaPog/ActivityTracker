import { useEffect, useRef, useState, type PointerEvent } from "react";
import { pan, zoomAt, clampSpan, type Span } from "./span";

/** How far the mouse moves before a press is a drag, in px. */
const DRAG_PX = 3;
const WHEEL_ZOOM = 1.25;
const WHEEL_PAN = 0.1;

interface Press {
  x: number;
  /** The span when the button went down. */
  from: Span;
  marking: boolean;
  dragged: boolean;
}

export interface Gestures {
  span: Span;
  day: Span;
  onSpan: (span: Span) => void;
  /** A click that was not a drag, at this instant. */
  onPick: (at: number) => void;
}

const instantAt = (el: Element, x: number, span: Span) => {
  const box = el.getBoundingClientRect();
  const part = box.width === 0 ? 0 : (x - box.left) / box.width;
  return span.lo + part * (span.hi - span.lo);
};

/** The wheel zooms around the cursor, with Shift it pans. */
function useWheel({ span, day, onSpan }: Gestures) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const el = ref.current;
    if (el === null) return;
    const wheel = (e: WheelEvent) => {
      e.preventDefault();
      // Shift turns the wheel sideways in the browser.
      const turn = Math.sign(e.deltaY || e.deltaX);
      const next = e.shiftKey
        ? pan(span, day, turn * (span.hi - span.lo) * WHEEL_PAN)
        : zoomAt(
            span,
            day,
            instantAt(el, e.clientX, span),
            turn > 0 ? WHEEL_ZOOM : 1 / WHEEL_ZOOM,
          );
      onSpan(next);
    };
    el.addEventListener("wheel", wheel, { passive: false });
    return () => {
      el.removeEventListener("wheel", wheel);
    };
  }, [span, day, onSpan]);
  return ref;
}

/**
 * Dragging pans, as on a map; Shift + drag marks a range and zooms into it;
 * a click without a drag picks (SPEC §9.3).
 */
export function useGestures(g: Gestures) {
  const ref = useWheel(g);
  const press = useRef<Press | null>(null);
  const [marked, setMarked] = useState<Span | null>(null);
  const move = (e: PointerEvent<HTMLDivElement>) => {
    const p = press.current;
    if (p === null) return;
    const el = e.currentTarget;
    p.dragged ||= Math.abs(e.clientX - p.x) > DRAG_PX;
    if (!p.dragged) return;
    if (p.marking) {
      const ends = [p.x, e.clientX].map((x) => instantAt(el, x, p.from));
      setMarked({ lo: Math.min(...ends), hi: Math.max(...ends) });
    } else {
      const by = instantAt(el, p.x, p.from) - instantAt(el, e.clientX, p.from);
      g.onSpan(pan(p.from, g.day, by));
    }
  };
  const up = (e: PointerEvent<HTMLDivElement>) => {
    const p = press.current;
    press.current = null;
    if (p === null) return;
    if (!p.dragged) g.onPick(instantAt(e.currentTarget, e.clientX, g.span));
    else if (marked) g.onSpan(clampSpan(marked, g.day));
    setMarked(null);
  };
  return {
    ref,
    /** The range being marked with Shift + drag. */
    marked,
    handlers: {
      onPointerDown: (e: PointerEvent<HTMLDivElement>) => {
        if (e.button !== 0) return;
        // jsdom has no pointer capture.
        if (typeof e.currentTarget.setPointerCapture === "function")
          e.currentTarget.setPointerCapture(e.pointerId);
        press.current = {
          x: e.clientX,
          from: g.span,
          marking: e.shiftKey,
          dragged: false,
        };
      },
      onPointerMove: move,
      onPointerUp: up,
    },
  };
}
